//! The messages, the commands and the out-messages of the writes (COMP-1, COMP-4; chapter 14 of the
//! zendo book, WRITE-13): a write starts, follows a rename, comes back or fails; an external change
//! merges with the text that waits. The writes ask for each write with a command, which the parent
//! passes up to the runtime (COMP-6). The undo history of the documents is `core::docs::logs`.
use super::Writes;
use crate::core::shared::{AfterWrite, BaseHash};
use crate::text::shared::Shared;
use std::path::PathBuf;

/// A command of the writes, which the runtime does (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Write `body` to the document `path` if the file is still the base `base`: its text, or the
    /// hash of its bytes (none: no file); else answer with what it holds, and write nothing
    /// (WRITE-10, WRITE-13, WRITE-15). `queued`: the core built `body` on the body of the write of
    /// the path before it, which still waits or runs, and not on the file (WRITE-2). `new`: a new
    /// note, which a file that is there does not take (NOTE-35).
    Write {
        path: PathBuf,
        body: Shared,
        base: Option<BaseHash>,
        queued: bool,
        new: bool,
    },
}

/// What the runtime tells the writes: the root gives it on through the docs group (COMP-6).
#[derive(Debug)]
pub enum News {
    /// The write of the document `path` ended: the text that the file holds now, or the failure
    /// (WRITE-3).
    Written {
        path: PathBuf,
        result: Result<Shared, String>,
    },
    /// The writer of the runtime ended the writes of `path` up to its request `done`, counted from
    /// the start, with the requests that a later one took the place of (WRITE-2, S76-21).
    Ended { path: PathBuf, done: u64 },
    /// The file `path` holds `disk`, which no request of the model made: the write did not run
    /// (WRITE-10, WRITE-12).
    Outside { path: PathBuf, disk: String },
    /// A new note did not take the file `asked` that is there: the runtime wrote it to `at`, the
    /// next free name beside it (NOTE-35).
    Placed { asked: PathBuf, at: PathBuf },
    /// The write of `path` met a backup that waits for the choice of the user: nothing is written
    /// (WRITE-26).
    Waits { path: PathBuf },
}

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
    /// A load found the file `path` (`there`), or did not (S76-17).
    Seen { path: PathBuf, there: bool },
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
}

impl Writes {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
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
            Msg::Seen { path, there } => {
                self.seen(&path, there);
                None
            }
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
            } => vec![Out::Go(self.written(&path, &disk))],
            News::Written {
                path,
                result: Err(error),
            } => {
                let stopped = self.stopped_for(&path);
                self.failed(&path);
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
