//! How the store answers its messages.

use super::{Cmd, FileText, Hash, Latest, Msg, Out, Resolution, State, Store, Stored, Sub, Ticket};

type Effects<T> = (Vec<Cmd>, Vec<Out<T>>);
/// The parser of the parent: a valid text gives a `T`, the rest gives the reason.
type Parse<'p, T> = &'p dyn Fn(&str) -> Result<T, String>;

fn nothing<T>() -> Effects<T> {
    (Vec::new(), Vec::new())
}

fn fact<T>(out: Out<T>) -> Effects<T> {
    (Vec::new(), vec![out])
}

impl Store {
    /// The store and its first read of the file (CORE-7).
    pub fn init() -> (Self, Vec<Cmd>) {
        let mut store = Self {
            version: 0,
            written: 0,
            base: None,
            disk: Latest::new(None),
            state: State::Loading,
        };
        let first = store.read();
        (store, vec![first])
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    /// The file is watched once the first read told what it holds (SUB-1).
    pub fn subscriptions(&self) -> Vec<Sub> {
        if self.state == State::Loading {
            Vec::new()
        } else {
            vec![Sub::File]
        }
    }

    /// The version to write and the base of the write, or `None` when nothing may be written now
    /// (WRITE-26).
    pub fn pending(&self) -> Option<(u64, Option<Hash>)> {
        let may_write = matches!(self.state, State::Ready | State::Failed);
        (may_write && self.is_dirty()).then_some((self.version, self.base))
    }

    pub fn is_saving(&self) -> bool {
        self.state == State::Ready && self.is_dirty()
    }

    fn is_dirty(&self) -> bool {
        self.version != self.written
    }

    fn in_conflict(&self) -> bool {
        matches!(self.state, State::Conflict { .. })
    }

    /// Each way out of the conflict closes its dialog, so the dialog never outlives it.
    pub fn update<T>(&mut self, msg: Msg, parse: impl Fn(&str) -> Result<T, String>) -> Effects<T> {
        let was_in_conflict = self.in_conflict();
        let (cmds, mut outs) = self.answer(msg, &parse);
        if was_in_conflict && !self.in_conflict() {
            outs.push(Out::ConflictEnded);
        }
        (cmds, outs)
    }

    fn answer<T>(&mut self, msg: Msg, parse: Parse<T>) -> Effects<T> {
        match msg {
            Msg::Read { ticket, result } => self.answer_read(ticket, result, parse),
            Msg::Written { version, hash } => {
                self.written = self.written.max(version);
                self.base = Some(hash);
                if self.state == State::Failed {
                    self.state = State::Ready;
                }
                (self.know(Some(hash)), Vec::new())
            }
            Msg::WriteFailed { error, .. } => {
                // Only a state that writes can fail to: no late answer unblocks a different one.
                if matches!(self.state, State::Ready | State::Failed) {
                    self.state = State::Failed;
                }
                fact(Out::WriteFailed(error))
            }
            Msg::Conflict { mine, disk } => {
                let (mine_valid, disk_valid) = (parse(&mine).is_ok(), parse(&disk.text).is_ok());
                let reread = self.know(Some(disk.hash));
                // "Take disk" beside a backup that is not valid met a file that is not valid now.
                if !mine_valid && !disk_valid {
                    return (reread, self.block().1);
                }
                self.state = State::Conflict { mine };
                (
                    reread,
                    vec![Out::Conflict {
                        mine_valid,
                        disk_valid: Some(disk_valid),
                    }],
                )
            }
            Msg::Changed if self.state == State::Loading => nothing(),
            Msg::Changed => (vec![self.read()], Vec::new()),
            Msg::WatchFailed(error) => fact(Out::WatchFailed(error)),
            Msg::Resolved(result) => self.resolved(result, parse),
            Msg::Touch => {
                self.version += 1;
                nothing()
            }
            Msg::Unblock => {
                if self.state == State::Invalid {
                    self.state = State::Ready;
                }
                nothing()
            }
            Msg::KeepMine => self.choose(|mine, disk| Resolution::KeepMine {
                text: mine.to_owned(),
                base: disk,
            }),
            Msg::TakeDisk => self.choose(|mine, disk| Resolution::TakeDisk {
                mine: mine.to_owned(),
                base: disk,
            }),
        }
    }

    /// A choice counts only while the conflict waits, and it is a choice between the two
    /// versions that the user saw: the command names the version from outside that the demo
    /// knows, and the disk does nothing to a different one (WRITE-10, WRITE-19).
    fn choose<T>(&self, resolution: impl Fn(&str, Option<Hash>) -> Resolution) -> Effects<T> {
        match &self.state {
            State::Conflict { mine } => (
                vec![Cmd::Resolve(resolution(mine, *self.disk.value()))],
                Vec::new(),
            ),
            _ => nothing(),
        }
    }

    /// A read of the file. An older read that still runs is not worth a cancel: a small file is
    /// read at once, and the ticket discards its answer (TICKET-3).
    fn read(&mut self) -> Cmd {
        Cmd::Read(self.disk.start().0)
    }

    /// The demo learned what the disk holds with no read: from its own write, or from a write
    /// that the disk refused. It is a second source of `disk`, so it takes a ticket of its own
    /// and answers it at once: `resolve` stays the only writer (TICKET-2), and a read that was
    /// asked before is old (TICKET-1), because it may hold the file as it was before.
    ///
    /// A read follows. A different program can write after the demo, before this answer comes,
    /// and the read of that change can be lost: as old, or because the demo had unsaved changes
    /// then. The read of the own text changes nothing (WRITE-14).
    fn know(&mut self, hash: Option<Hash>) -> Vec<Cmd> {
        let (ticket, _) = self.disk.start();
        self.disk.resolve(ticket, hash);
        vec![self.read()]
    }

    /// The answer to the latest read tells what the disk holds; a read that failed tells nothing
    /// new. What that means for the model depends on the state.
    fn answer_read<T>(
        &mut self,
        ticket: Ticket,
        result: Result<Stored, String>,
        parse: Parse<T>,
    ) -> Effects<T> {
        let known = *self.disk.value();
        let found = result
            .as_ref()
            .map_or(known, |stored| stored.file.as_ref().map(|f| f.hash));
        if !self.disk.resolve(ticket, found) {
            return nothing();
        }
        match self.state {
            State::Loading => self.first_read(result, parse),
            State::Blocked | State::Unread => self.read_blocked(result, parse),
            State::Conflict { .. } if found == known => nothing(),
            State::Conflict { .. } => self.read_in_conflict(result, parse),
            _ => self.read_again(result, parse),
        }
    }

    /// At the start, a backup is a write that did not end, or a conflict that the user did not
    /// settle (TEA-13, WRITE-23). The board shows the file if it is valid, else the backup. With
    /// no valid version there is nothing to choose, and the backup waits (WRITE-27).
    fn first_read<T>(&mut self, result: Result<Stored, String>, parse: Parse<T>) -> Effects<T> {
        match result {
            Err(error) => {
                self.state = State::Unread;
                fact(Out::ReadFailed(error))
            }
            Ok(Stored {
                file,
                backup: Some(mine),
            }) => {
                self.base = file.as_ref().map(|f| f.hash);
                let disk = file.map(|f| parse(&f.text));
                let ours = parse(&mine);
                let conflict = Out::Conflict {
                    mine_valid: ours.is_ok(),
                    disk_valid: disk.as_ref().map(Result::is_ok),
                };
                let Some(shown) = disk.and_then(Result::ok).or(ours.ok()) else {
                    return self.block();
                };
                self.state = State::Conflict { mine };
                (
                    Vec::new(),
                    vec![
                        Out::Loaded {
                            state: shown,
                            outside: false,
                        },
                        conflict,
                    ],
                )
            }
            Ok(Stored {
                file: None,
                backup: None,
            }) => {
                self.base = None;
                self.state = State::Ready;
                fact(Out::Missing)
            }
            Ok(Stored {
                file: Some(file),
                backup: None,
            }) => self.read_file(file, parse),
        }
    }

    /// No version is valid, and the backup waits: nothing to choose, so no conflict (WRITE-27).
    fn block<T>(&mut self) -> Effects<T> {
        let again = self.state == State::Blocked;
        self.state = State::Blocked;
        fact(Out::Blocked { again })
    }

    /// While the store is blocked, or after a first read that failed, a read tells what the two
    /// files hold now, as the first read did: the user can repair the file or remove the backup while the demo runs. A file with no
    /// backup is taken also when it did not change. A read that failed tells nothing new.
    fn read_blocked<T>(&mut self, result: Result<Stored, String>, parse: Parse<T>) -> Effects<T> {
        match result {
            Err(_) => nothing(),
            Ok(Stored {
                file: Some(file),
                backup: None,
            }) => self.take(file, true, parse),
            found => self.first_read(found, parse),
        }
    }

    /// While the demo runs, the file alone counts. A backup belongs to a write that runs now or
    /// to a different demo; a file that is gone or cannot be read leaves the board as it is.
    fn read_again<T>(&mut self, result: Result<Stored, String>, parse: Parse<T>) -> Effects<T> {
        match result {
            Ok(Stored {
                file: Some(file), ..
            }) => self.read_file(file, parse),
            Ok(Stored { file: None, .. }) | Err(_) => nothing(),
        }
    }

    /// The file changed again while the user decides: the version from outside is now the new
    /// file, or nothing when the file is gone, and "keep mine" writes over that. The version of
    /// the demo stays.
    ///
    /// When that leaves no version that the user can choose, this conflict ends, and the two
    /// files are handled as the first read handles them: the backup can be gone too by now.
    fn read_in_conflict<T>(
        &mut self,
        result: Result<Stored, String>,
        parse: Parse<T>,
    ) -> Effects<T> {
        let Ok(stored) = result else { return nothing() };
        let disk_valid = stored.file.as_ref().map(|f| parse(&f.text).is_ok());
        let mine_valid = matches!(&self.state, State::Conflict { mine } if parse(mine).is_ok());
        if mine_valid || disk_valid == Some(true) {
            return fact(Out::DiskChanged { disk_valid });
        }
        let (cmds, mut outs) = self.first_read(Ok(stored), parse);
        // A conflict that the files give now is a new one, with a dialog of its own.
        if self.in_conflict() {
            outs.insert(0, Out::ConflictEnded);
        }
        (cmds, outs)
    }

    /// A file from the disk replaces a state without changes (WRITE-11). The echo of the own write
    /// has the hash of the base and changes nothing (WRITE-14). Unsaved changes stay: their write
    /// finds the different hash and gives the conflict (WRITE-10).
    fn read_file<T>(&mut self, file: FileText, parse: Parse<T>) -> Effects<T> {
        let has_changes = self.is_dirty() && matches!(self.state, State::Ready | State::Failed);
        if self.base == Some(file.hash) || has_changes {
            return nothing();
        }
        let outside = self.state != State::Loading;
        self.take(file, outside, parse)
    }

    /// The model becomes the file, so it has nothing to save.
    fn take<T>(&mut self, file: FileText, outside: bool, parse: Parse<T>) -> Effects<T> {
        self.base = Some(file.hash);
        match parse(&file.text) {
            Ok(state) => {
                self.state = State::Ready;
                self.written = self.version;
                fact(Out::Loaded { state, outside })
            }
            Err(error) => self.invalid(error),
        }
    }

    /// `again` when the screen had no valid version before either: the parent then keeps the
    /// state that it made for the first one.
    fn invalid<T>(&mut self, error: String) -> Effects<T> {
        let again = matches!(self.state, State::Invalid | State::Blocked | State::Unread);
        self.state = State::Invalid;
        fact(Out::Invalid { error, again })
    }

    /// The model becomes the file as the choice left it, also when the file changed once more
    /// before "take disk" (WRITE-10).
    fn resolved<T>(&mut self, result: Result<FileText, String>, parse: Parse<T>) -> Effects<T> {
        if !self.in_conflict() {
            return nothing();
        }
        match result {
            Ok(file) => {
                let reread = self.know(Some(file.hash));
                let (_, outs) = self.take(file, false, parse);
                (reread, outs)
            }
            Err(error) => fact(Out::ResolveFailed(error)),
        }
    }
}
