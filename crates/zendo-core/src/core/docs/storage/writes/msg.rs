//! The messages, the commands and the out-messages of the writes (COMP-1, COMP-4; chapter 14 of the
//! zendo book, WRITE-13): a write starts, follows a rename, comes back or fails; an external change
//! merges with the text that waits. The writes ask for each write with a command, which the parent
//! passes up to the runtime (COMP-6). The undo history of the documents is `core::docs::logs`.
use super::Writes;
pub use crate::core::shared::writes_io::{Cmd, News};
use crate::core::shared::{AfterWrite, BaseHash};
use crate::text::shared::Shared;
use std::path::PathBuf;

/// A message of the writes.
#[derive(Debug)]
pub enum Msg {
    /// A write of `text` to `path` starts; `known`: the text of the file as the model knew it.
    Ask {
        path: PathBuf,
        text: Shared,
        known: Option<Shared>,
    },
    /// The file `old` is `new` now.
    Renamed { old: PathBuf, new: PathBuf },
    /// `step` goes on when the writes of `path` are done.
    Then { path: PathBuf, step: AfterWrite },
    /// What the runtime tells of a write: it ended or failed, the requests of a path ended, or the
    /// file changed outside while the write waits.
    News(News),
    /// A backup of `path` waits: its writes wait for the choice (WRITE-26). `text`: the text of
    /// zendo that waits, when none waits yet; `disk`: what the file holds.
    Hold {
        path: PathBuf,
        text: Option<String>,
        disk: Option<String>,
    },
    /// A backup of `path` waits, which holds the text of zendo `zendo`: its writes wait for the
    /// choice (WRITE-26), and a text that waits and that the backup does not hold is in no file:
    /// it is not saved (WRITE-3, S74-20).
    Held {
        path: PathBuf,
        zendo: Option<String>,
    },
    /// A command of the backup of `path` failed, which holds the text of zendo `zendo`: the
    /// failure goes on for a held text in no file that kept a quit once (WRITE-7, S74-26).
    BackupFailed {
        path: PathBuf,
        zendo: Option<String>,
    },
    /// No backup of `path` waits: the file holds `disk` (none: as the model knew it). With `write`,
    /// the text of zendo that waits, or `text` in its place, goes on that file; else it goes.
    Release {
        path: PathBuf,
        disk: Option<String>,
        write: bool,
        text: Option<String>,
    },
    /// The backup of `path` went with no choice of this zendo: what the file holds is not known,
    /// and the text that waits goes only by the check of WRITE-10 (S74-2).
    Unknown(PathBuf),
    /// A write of the path failed during an exit: zendo stays open this time (WRITE-7).
    ExitStopped(PathBuf),
    /// The user quits: each text whose write failed goes once more (WRITE-7, S76-12).
    Retry,
    /// The user quits while the texts of zendo `0` are in no file: each one that no exit stopped
    /// for stops this one (WRITE-7, S74-20, B4B-94).
    Quit(Vec<PathBuf>),
    /// The document was deleted in zendo (S76-16).
    Deleted(PathBuf),
    /// The newest load read or found busy the files `there`, and names the files `gone` as gone:
    /// the files of the failed writes are there, or not; another file keeps its mark (S76-17,
    /// S76-22, S76-28).
    Saw {
        there: Vec<PathBuf>,
        gone: Vec<PathBuf>,
    },
    /// The user chose a backup that was there: the file holds `chosen`. The text that waits goes
    /// into a new backup unless the file holds it; else the path is free (S74-14).
    Apart {
        path: PathBuf,
        chosen: Option<String>,
    },
    /// No backup of `path` waits: the file holds the version that the user chose, `chosen`; `zendo`:
    /// the text of zendo in the backup; `typed`: the text that the editors saved and their own
    /// text (S74-3, S74-17).
    Chosen {
        path: PathBuf,
        chosen: Option<String>,
        zendo: Option<String>,
        typed: Option<(String, String)>,
    },
    /// The step of the group ended, with the outs of each update that it started: the writes tell
    /// the paths whose write waits, when they changed since they told them last (WRITE-13). The
    /// docs group settles after each message of the storage group, so the paths that the library
    /// keeps end equal to these.
    Settle,
    /// The write of `body` to `path` goes to the runtime, on the file that holds `base`; `queued`
    /// and `new` as the command says (S76-25).
    Send {
        path: PathBuf,
        body: Shared,
        base: Option<Shared>,
        queued: bool,
        new: bool,
    },
}

/// What the writes tell their parent.
#[derive(Debug, PartialEq, Eq)]
pub enum Out {
    /// The base of the write that starts.
    Base(super::Base),
    /// A command for the runtime.
    Do(Cmd),
    /// The step waits for the writes.
    Waits,
    /// The runtime wrote the file: the steps that waited for the writes go on now.
    Go(Vec<AfterWrite>),
    /// The write of `path` failed with `error`: its text waits for one more try (WRITE-3).
    /// `stopped`: an exit stopped once for this text already, so another one does not (S76-3).
    Failed {
        path: PathBuf,
        error: String,
        stopped: bool,
    },
    /// The text of the model merged with the change outside.
    Merged(String),
    /// The change outside meets the text of the model `0`, which stays for the backup (WRITE-18).
    Meets(String),
    /// The write waits for the choice of a version (WRITE-26).
    Held,
    /// Write `body` over the file that holds `base`: the text that waited for the choice.
    Again { body: Shared, base: Option<Shared> },
    /// Write `body` to `path` over the file that holds `base`: the text that waits, on the file
    /// that an answer told, when no request of it is out (S76-19).
    Resend {
        path: PathBuf,
        body: Shared,
        base: Option<Shared>,
    },
    /// The runtime gave a new note the file `at` in place of `asked`: the document follows the
    /// file (NOTE-35).
    Placed { asked: PathBuf, at: PathBuf },
    /// A write of `path` met a backup that waits: the backups look at the two files (WRITE-26).
    BackupWaits(PathBuf),
    /// Write `body` to `path` once more: its write failed, and the user quits (WRITE-7, S76-12).
    Retry { path: PathBuf, body: Shared },
    /// The quit stays open once for a text of zendo in no file (WRITE-7, WRITE-34, S74-20).
    Stays,
    /// The text of zendo `0`, which the chosen file does not hold, waits for a new backup: its
    /// writes are held on the chosen file (S74-14).
    Apart(String),
    /// The paths whose write waits, also after a failure, sorted: they changed since the writes
    /// told them last; a load leaves them out (WRITE-13).
    Waiting(Vec<PathBuf>),
    /// The text of `path` that waits is in no file: the editors mark it as not saved (WRITE-3).
    NotWritten(PathBuf),
    /// A command of the backup of `path` failed for a text in no file that kept a quit once: the
    /// root keeps the words of the quit (WRITE-7, S74-26).
    BackupFailed(PathBuf),
    /// The writes of `path` ran before the message and run no more: the loads that waited for them
    /// go (WRITE-31, S75-12). It comes last.
    Settled(PathBuf),
    /// The editors and the library take `text` as the text of `path` (S74-3).
    Take { path: PathBuf, text: String },
    /// The library has `body` as the text of `path` (WRITE-13).
    HasText { path: PathBuf, body: Shared },
    /// Words for the status line.
    Flash(String),
    /// The documents load again (S74-2).
    Reload,
    /// The text of zendo `own` meets the chosen file `path`: it goes beside the file, with its
    /// question again (S74-22).
    KeepBoth { path: PathBuf, own: String },
}

impl Msg {
    /// The path whose writes the message can end: a rename takes them to the new path.
    fn settles(&self) -> Option<&PathBuf> {
        match self {
            Msg::Renamed { new, .. } => Some(new),
            Msg::News(
                News::Ended { path, .. } | News::Written { path, .. } | News::Outside { path, .. },
            )
            | Msg::Release { path, .. }
            | Msg::Apart { path, .. }
            | Msg::Unknown(path)
            | Msg::Hold { path, .. }
            | Msg::Held { path, .. }
            | Msg::Chosen { path, .. } => Some(path),
            _ => None,
        }
    }
}

impl Writes {
    /// The message changes the writes; when the writes of the path that it can end ran before it
    /// and run no more, the writes tell it last (WRITE-31, S75-12).
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let named = msg.settles().cloned();
        let ran = named.as_deref().is_some_and(|path| self.runs(path));
        let mut outs = self.apply(msg);
        let stopped = named.filter(|path| ran && !self.runs(path));
        outs.extend(stopped.map(Out::Settled));
        outs
    }

    fn apply(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::Ask { path, text, known } => {
                let base = Out::Base(self.ask(&path, text, known));
                return [base]
                    .into_iter()
                    .chain(self.held.contains(&path).then_some(Out::Held))
                    .collect();
            }
            Msg::Renamed { old, new } => {
                self.renamed(&old, &new);
                None
            }
            Msg::Then { path, step } => self.then(&path, step).then_some(Out::Waits),
            Msg::News(news) => return self.told(news),
            Msg::Hold { path, text, disk } => {
                self.hold(path, text, disk);
                None
            }
            Msg::BackupFailed { path, zendo } => self.backup_failed(path, zendo.as_deref()),
            Msg::Held { path, zendo } => self.held(path, zendo.as_deref()),
            Msg::Release {
                path,
                disk,
                write,
                text,
            } => self.release(&path, disk, write, text),
            Msg::Unknown(path) => self.unknown(&path),
            Msg::ExitStopped(path) => {
                self.stop_exit(path);
                None
            }
            Msg::Retry => return self.retries(),
            Msg::Quit(in_no_file) => self.quit(in_no_file),
            Msg::Deleted(path) => {
                self.deleted(&path);
                None
            }
            Msg::Saw { there, gone } => {
                self.saw(&there, &gone);
                None
            }
            Msg::Apart { path, chosen } => self.apart(path, chosen),
            Msg::Settle => self.tell(),
            Msg::Chosen {
                path,
                chosen,
                zendo,
                typed,
            } => return self.chosen(path, chosen, zendo, typed),
            Msg::Send {
                path,
                body,
                base,
                queued,
                new,
            } => {
                self.sent(&path);
                let base = base.map(BaseHash::shared);
                Some(Out::Do(Cmd::Write {
                    path,
                    body,
                    base,
                    queued,
                    new,
                }))
            }
        };
        out.into_iter().collect()
    }

    /// What the runtime tells of the writes.
    fn told(&mut self, news: News) -> Vec<Out> {
        match news {
            News::Written {
                path,
                result: Ok(disk),
                ..
            } => vec![Out::Go(self.written(&path, &disk))],
            News::Written {
                path,
                result: Err(error),
                request,
            } => {
                let stopped = self.stopped_for(&path);
                self.failed(&path, request);
                vec![Out::Failed {
                    path,
                    error,
                    stopped,
                }]
            }
            News::Ended { path, done } => self.ended(&path, done),
            News::Outside { path, disk } => {
                let told = self.outside(&path, &disk);
                told.map(|merged| merged.map_or_else(Out::Meets, Out::Merged))
                    .into_iter()
                    .collect()
            }
            News::Placed { asked, at } => vec![Out::Placed { asked, at }],
            News::Waits { path } => vec![Out::BackupWaits(path)],
        }
    }
}
