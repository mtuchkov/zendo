//! The writes that wait for the runtime and the undo history of the documents as components
//! (COMP-1, COMP-4; chapter 14 of the zendo book, WRITE-13, UNDO-4): a write starts, follows a
//! rename, comes back or fails; an external change merges with the text that waits; the history
//! of a document is kept, goes with it, or follows its name. The parent sends the writes to the
//! runtime and writes the history file (COMP-7).
use super::{AfterWrite, Writes};
use crate::setup::logs::Logs;
use crate::text::loglet::Loglet;
use crate::text::shared::Shared;
use std::path::PathBuf;

/// A message of the writes.
#[derive(Debug)]
pub enum Msg {
    /// A write of `text` to `path` starts; `known`: the text of the file as the model knew it.
    Ask { path: PathBuf, text: Shared, known: Option<Shared> },
    /// The file `old` is `new` now.
    Renamed { old: PathBuf, new: PathBuf },
    /// `step` goes on when the writes of `path` are done.
    Then { path: PathBuf, step: AfterWrite },
    /// The runtime wrote `path`, which has `disk` now; the write failed.
    Written { path: PathBuf, disk: Shared },
    Failed(PathBuf),
    /// `path` changed outside to `disk` while a write waits.
    Outside { path: PathBuf, disk: String },
    /// A backup of `path` waits: its writes wait for the choice (WRITE-26). `text`: the text of
    /// zendo that waits, when none waits yet; `disk`: what the file holds.
    Hold { path: PathBuf, text: Option<String>, disk: Option<String> },
    /// No backup of `path` waits: the file holds `disk` (none: as the model knew it). With `write`,
    /// the text of zendo that waits, or `text` in its place, goes on that file; else it goes.
    Release { path: PathBuf, disk: Option<String>, write: bool, text: Option<String> },
    /// The backup of `path` went with no choice of this zendo: what the file holds is not known,
    /// and the text that waits goes only by the check of WRITE-10 (S74-2).
    Unknown(PathBuf),
    /// A write of the path failed during an exit: zendo stays open this time (WRITE-7).
    ExitStopped(PathBuf),
    /// The document was deleted in zendo (S76-16).
    Deleted(PathBuf),
    /// A load found the file `path` (`there`), or did not (S76-17).
    Seen { path: PathBuf, there: bool },
    /// The runtime ended the requests of `path` up to its request `done` (S76-21).
    Ended { path: PathBuf, done: u64 },
    /// A write of `path` goes to the runtime (S76-25).
    Sent(PathBuf),
}

/// What the writes tell their parent.
#[derive(Debug, PartialEq, Eq)]
pub enum Out {
    /// The base of the write that starts.
    Base(super::Base),
    /// The step waits for the writes.
    Waits,
    /// The steps that waited for the writes go on now.
    Go(Vec<AfterWrite>),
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
    Resend { path: PathBuf, body: Shared, base: Option<Shared> },
}

impl Writes {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::Ask { path, text, known } => {
                let base = Out::Base(self.ask(&path, text, known));
                return [base].into_iter().chain(self.held.contains(&path).then_some(Out::Held)).collect();
            }
            Msg::Renamed { old, new } => {
                self.renamed(&old, &new);
                None
            }
            Msg::Then { path, step } => self.then(&path, step).then_some(Out::Waits),
            Msg::Written { path, disk } => Some(Out::Go(self.written(&path, &disk))),
            Msg::Failed(path) => {
                self.failed(&path);
                None
            }
            Msg::Outside { path, disk } => self.outside(&path, &disk).map(|merged| merged.map_or_else(Out::Meets, Out::Merged)),
            Msg::Hold { path, text, disk } => {
                self.hold(path, text, disk);
                None
            }
            Msg::Release { path, disk, write, text } => self.release(&path, disk, write, text),
            Msg::Unknown(path) => self.unknown(&path),
            Msg::ExitStopped(path) => {
                self.stop_exit(path);
                None
            }
            Msg::Deleted(path) => {
                self.deleted(&path);
                None
            }
            Msg::Seen { path, there } => {
                self.seen(&path, there);
                None
            }
            Msg::Ended { path, done } => return self.ended(&path, done),
            Msg::Sent(path) => {
                self.sent(&path);
                None
            }
        };
        out.into_iter().collect()
    }
}

/// A message of the undo history of the documents.
#[derive(Debug)]
pub enum LogsMsg {
    /// Keep the history `log` of `rel` with its text.
    Put { rel: String, log: Loglet, text: Shared, at: chrono::DateTime<chrono::Local> },
    /// The history of `rel` goes; the history of `old` is the history of `new` now.
    Remove(String),
    Rename { old: String, new: String },
    /// The histories of the saved state came, at the start.
    Loaded(SavedLogs),
}

/// The histories of the saved state.
pub struct SavedLogs(pub Box<Logs>);

impl std::fmt::Debug for SavedLogs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SavedLogs")
    }
}

/// The history after the message; true when the history file has to be written again.
pub fn logs_update(logs: &mut Logs, msg: LogsMsg) -> bool {
    match msg {
        LogsMsg::Put { rel, log, text, at } => {
            logs.put(&rel, log, text, at);
            false
        }
        LogsMsg::Loaded(saved) => {
            *logs = *saved.0;
            false
        }
        LogsMsg::Remove(rel) => logs.remove(&rel),
        LogsMsg::Rename { old, new } => logs.rename(&old, &new),
    }
}

#[cfg(test)]
#[path = "writes_msg_tests.rs"]
mod tests;
