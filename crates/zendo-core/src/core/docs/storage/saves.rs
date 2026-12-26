//! The saves of the storage group: a save starts in the writes, each write goes to the runtime as a
//! request that the writes count, and what the runtime tells the writes goes to them (WRITE-2,
//! WRITE-13, WRITE-31, S76-21, S76-25, S76-27).
use super::writes::{Msg as WritesMsg, News, Out as Said};
use super::{Out, Storage, conflicts, msg};
use crate::core::shared::Ticket;
use crate::text::shared::Shared;
use std::path::{Path, PathBuf};

impl Storage {
    /// The name that a save of `path` goes under, and the name under which the library keeps its
    /// text; `new` for the first save of a new note. While a held move takes the note to its last
    /// name, each save of any of its names waits under that name, behind the saves before it
    /// (B4B-172). Else, while a move that went to the runtime takes the note to a new name, a save
    /// of the new name goes under the name where the writes of the file are: one queue keeps the
    /// saves of both names in their order, after the move, and the runtime follows the move to the
    /// file, also of a folder (B4B-153, B4B-170, B4B-171). While a move of `path` waits for its
    /// answer, the library has the text under the new name (S76-27).
    fn save_target(&self, path: PathBuf, new: bool) -> (PathBuf, PathBuf) {
        let last = self.moving.last_name(&path);
        let path = match self.moving.held_over(&last) {
            _ if new => path,
            Some(_) => last,
            None => self.moving.sent_source(&path).unwrap_or(path),
        };
        let moved = self.moving.to(&path).filter(|_| !new);
        let named = moved.unwrap_or_else(|| path.clone());
        (path, named)
    }

    /// The names under which the library may have the text of a save of `path`, the first one
    /// first: the base of the save is the first text that the library has (WRITE-13). A save under
    /// a name that a held move of a folder goes to takes its base from the file where the moves
    /// take it from (B4B-92). Through the move of a folder, the library has the note under its new
    /// folder; a file that a move leaves itself is not followed: a new note that took its name is
    /// another note (NOTE-35).
    pub(super) fn save_names(&self, path: &Path, new: bool) -> Vec<PathBuf> {
        let (path, named) = self.save_target(path.to_path_buf(), new);
        let in_folder = (!self.moving.from(&path)).then(|| self.moving.last_name(&path));
        [Some(named), Some(self.moving.source_of(&path)), in_folder]
            .into_iter()
            .flatten()
            .collect()
    }

    /// The save of `body` to `path` starts in the writes, with the text `known` that the library
    /// has, while the load `waiting` waits; the library and the read view take the text. A new
    /// note that took the old name of a moved note has no base, so it goes to a free name and
    /// never over the moved note (NOTE-35).
    pub(super) fn save(
        &mut self,
        path: PathBuf,
        body: Shared,
        new: bool,
        (known, waiting): (Option<Shared>, Option<Ticket>),
    ) -> Vec<Out> {
        let (path, named) = self.save_target(path, new);
        // A new note whose write failed is still new: its write goes to a free name (S76-18).
        let new = new || self.writes.new_again(&path);
        let outs = self.writes.update(WritesMsg::Ask {
            path: path.clone(),
            text: body.clone(),
            known,
        });
        let held = outs.contains(&Said::Held);
        let base = outs
            .into_iter()
            .find_map(|o| if let Said::Base(b) = o { Some(b) } else { None })
            .expect("a write gives its base");
        // The note pane in read mode that holds the document shows the new text (DOC-1).
        let mut said = vec![
            Out::HasText {
                path: named,
                body: body.clone(),
            },
            Out::Rebase {
                path: path.clone(),
                text: body.trim_new_lines(),
            },
        ];
        // A backup of the file waits: the write waits for the choice, and the question comes again
        // (WRITE-26).
        if held {
            let text = body.to_string();
            said.extend(super::backups::conflicts_msg(
                self,
                conflicts::Msg::Again { path, text },
            ));
            return said;
        }
        self.load_before.asked(&path, &body, waiting);
        // A held move goes to this name: the write waits for it, so that the move finds no file
        // there and the note stays one file (B4B-82).
        if let Some(after) = self.moving.held_over(&path) {
            self.moving
                .hold((path, body, (base.text, base.queued, new)), after);
            return said;
        }
        said.push(self.write(path, body, (base.text, base.queued, new)));
        said
    }

    /// A write for the runtime, with its base, whether it waits on the write before it, and
    /// whether it is of a new note: each one is a request that the writes count, here and nowhere
    /// else (S76-25).
    pub(super) fn write(
        &mut self,
        path: PathBuf,
        body: Shared,
        (base, queued, new): (Option<Shared>, bool, bool),
    ) -> Out {
        let outs = self.writes_update(WritesMsg::Send {
            path,
            body,
            base,
            queued,
            new,
        });
        let asked = outs.into_iter().find_map(|out| {
            if let Said::Do(write) = out {
                Some(write)
            } else {
                None
            }
        });
        Out::Write(asked.expect("the writes ask for each write that starts"))
    }

    /// The runtime ended the requests of `path` up to its request `done`: the text that waits goes
    /// on the file that an answer told, when none is out any more (S76-19, S76-21).
    fn ended(&mut self, path: PathBuf, done: u64) -> Vec<Out> {
        let outs = self.writes_update(WritesMsg::News(News::Ended { path, done }));
        let write = |storage: &mut Storage, out| match out {
            Said::Resend { path, body, base } => {
                Some(storage.write(path, body, (base, false, false)))
            }
            out => msg::writes_said(out),
        };
        outs.into_iter().filter_map(|o| write(self, o)).collect()
    }

    /// What the runtime tells the writes goes to them (COMP-6), while the load `waiting` waits: a
    /// failed write keeps its text in the editor, marked as not saved (WRITE-3); the end of the
    /// requests of a path settles it (S76-21); a change from outside merges into the text that
    /// waits (WRITE-12); a new note or a write that met a backup that waits goes on (NOTE-35,
    /// WRITE-26).
    fn news(&mut self, news: News, waiting: Option<Ticket>) -> Vec<Out> {
        match news {
            News::Written {
                ref path,
                result: Err(_),
            } => {
                let marked = Out::NotWritten(path.clone());
                let mut said = self.writes_msg(WritesMsg::News(news));
                said.push(marked);
                said
            }
            News::Written {
                ref path,
                result: Ok(ref disk),
            } if self.load_from_before(path, disk, waiting) => vec![Out::Old(news)],
            news @ News::Written { .. } => self.writes_msg(WritesMsg::News(news)),
            News::Ended { path, done } => self.ended(path, done),
            News::Outside { path, disk } => self.outside(path, disk, waiting),
            news @ (News::Placed { .. } | News::Waits { .. }) => self.told(news),
        }
    }

    /// What the writes tell of a new note or of a write that met a backup that waits: the backup
    /// goes to the backups (WRITE-26, COMP-7); a new note goes to the root, which keeps the names
    /// of the new notes (NOTE-35, COMP-3).
    fn told(&mut self, news: News) -> Vec<Out> {
        let outs = self.writes_update(WritesMsg::News(news));
        let said = |storage: &mut Storage, out| match out {
            Said::BackupWaits(path) => {
                super::backups::conflicts_msg(storage, conflicts::Msg::Look(path))
            }
            out => msg::writes_said(out).into_iter().collect(),
        };
        outs.into_iter().flat_map(|out| said(self, out)).collect()
    }

    /// The file `path` changed outside to `disk` while a write waits: the change merges into the
    /// text that waits, the editors and the library take it, and the merged text is written, while
    /// the load `waiting` waits (UNDO-6, WRITE-12); a change that meets the text of zendo keeps
    /// both (WRITE-18).
    fn outside(&mut self, path: PathBuf, disk: String, waiting: Option<Ticket>) -> Vec<Out> {
        let outs = self.writes_update(WritesMsg::News(News::Outside {
            path: path.clone(),
            disk: disk.clone(),
        }));
        if let Some(Said::Meets(own)) = outs.first() {
            let own = own.clone();
            return vec![Out::KeepBoth {
                path,
                own,
                chosen: false,
            }];
        }
        let Some(merged) = outs.into_iter().find_map(|o| {
            if let Said::Merged(m) = o {
                Some(m)
            } else {
                None
            }
        }) else {
            return Vec::new();
        };
        let merged = Shared::from(merged);
        let text = merged.trim_end_matches('\n').to_string();
        self.load_before.asked(&path, &merged, waiting);
        vec![
            Out::External {
                path: path.clone(),
                text,
            },
            Out::HasText {
                path: path.clone(),
                body: merged.clone(),
            },
            self.write(path, merged, (Some(disk.into()), false, false)),
        ]
    }

    /// The newest load tells whether the files of failed writes are there: a file that it read or
    /// found busy, of `there`, is there, a file of `gone` is not, and a file that it could not look
    /// at keeps its mark (S76-17, S76-22, S76-28).
    fn saw(&mut self, there: &[PathBuf], gone: &[PathBuf]) {
        let failed: Vec<PathBuf> = self
            .writes
            .unsaved()
            .map(|(path, ..)| path.clone())
            .collect();
        let seen = failed.into_iter().filter_map(|path| {
            match (there.contains(&path), gone.contains(&path)) {
                (true, _) => Some((path, true)),
                (false, true) => Some((path, false)),
                (false, false) => None,
            }
        });
        seen.collect::<Vec<_>>()
            .into_iter()
            .for_each(|(path, there)| drop(self.writes_update(WritesMsg::Seen { path, there })));
    }

    /// The user quits: a text whose write failed gets one more try; a deleted document has none
    /// (WRITE-7, S76-12, S76-16).
    fn retry(&mut self) -> Vec<Out> {
        let again = self.writes_update(WritesMsg::Retry);
        let retry = |out| match out {
            Said::Retry { path, body } => Some(Out::Retry { path, body }),
            _ => None,
        };
        again.into_iter().filter_map(retry).collect()
    }

    /// After the retries: each text of zendo in no file that no exit stopped for keeps zendo open
    /// once, with words that name each such text (B4B-94, S74-20, S74-6).
    fn quit(&mut self) -> Vec<Out> {
        let in_no_file = self.texts_in_no_file();
        let stays = self.writes_update(WritesMsg::Quit(in_no_file));
        if stays.contains(&Said::Stays) {
            vec![Out::Stays(self.quit_warning().unwrap_or_default())]
        } else {
            Vec::new()
        }
    }
}

/// The runtime ended the requests of `path` up to its request `done` (S76-21).
pub(super) fn ended(storage: &mut Storage, path: PathBuf, done: u64) -> Vec<Out> {
    storage.ended(path, done)
}

/// What the runtime tells the writes goes to them (COMP-6).
pub(super) fn news(storage: &mut Storage, news: News, waiting: Option<Ticket>) -> Vec<Out> {
    storage.news(news, waiting)
}

/// The newest load tells whether the files of failed writes are there (S76-22).
pub(super) fn saw(storage: &mut Storage, there: &[PathBuf], gone: &[PathBuf]) {
    storage.saw(there, gone)
}

/// The user quits: a text whose write failed gets one more try (WRITE-7).
pub(super) fn retry(storage: &mut Storage) -> Vec<Out> {
    storage.retry()
}

/// After the retries, a text of zendo in no file keeps zendo open once (S74-20).
pub(super) fn quit(storage: &mut Storage) -> Vec<Out> {
    storage.quit()
}
