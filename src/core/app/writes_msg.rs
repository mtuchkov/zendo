//! The writes that wait for the runtime and the undo history of the documents as components
//! (COMP-1, COMP-4; chapter 14 of the zendo book, WRITE-13, UNDO-4): a write starts, follows a
//! rename, comes back or fails; an external change merges with the text that waits; the history
//! of a document is kept, goes with it, or follows its name. The parent sends the writes to the
//! runtime and writes the history file (COMP-7).
use super::{AfterWrite, Writes};
use crate::setup::logs::Logs;
use crate::text::loglet::Loglet;
use std::path::PathBuf;

/// A message of the writes.
#[derive(Debug)]
pub enum Msg {
    /// A write of `text` to `path` starts; `known`: the text of the file as the model knew it.
    Ask { path: PathBuf, text: String, known: Option<String> },
    /// The file `old` is `new` now.
    Renamed { old: PathBuf, new: PathBuf },
    /// `step` goes on when the writes of `path` are done.
    Then { path: PathBuf, step: AfterWrite },
    /// The runtime wrote `path`, which has `disk` now; the write failed.
    Written { path: PathBuf, disk: String },
    Failed(PathBuf),
    /// The changes of the tabs that wait for a write wait no longer (TABS-15).
    DropTabs,
    /// `path` changed outside to `disk` while a write waits.
    Outside { path: PathBuf, disk: String },
}

/// What the writes tell their parent.
#[derive(Debug)]
pub enum Out {
    /// The base text of the write that starts.
    Base(Option<String>),
    /// The step waits for the writes.
    Waits,
    /// The steps that waited for the writes go on now.
    Go(Vec<AfterWrite>),
    /// The steps that waited for a write and do not go on.
    Dropped(Vec<AfterWrite>),
    /// The text of the model merged with the change outside.
    Merged(String),
}

impl Writes {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::Ask { path, text, known } => Some(Out::Base(self.ask(&path, &text, known.as_deref()))),
            Msg::Renamed { old, new } => {
                self.renamed(&old, &new);
                None
            }
            Msg::Then { path, step } => self.then(&path, step).then_some(Out::Waits),
            Msg::Written { path, disk } => Some(Out::Go(self.written(&path, &disk))),
            Msg::Failed(path) => Some(Out::Dropped(self.failed(&path))),
            Msg::DropTabs => Some(Out::Dropped(self.drop_tabs())),
            Msg::Outside { path, disk } => self.outside(&path, &disk).map(Out::Merged),
        };
        out.into_iter().collect()
    }
}

/// A message of the undo history of the documents.
#[derive(Debug)]
pub enum LogsMsg {
    /// Keep the history `log` of `rel` with its text.
    Put { rel: String, log: Loglet, text: String, at: chrono::DateTime<chrono::Local> },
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
