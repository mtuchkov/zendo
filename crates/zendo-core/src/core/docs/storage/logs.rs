//! The undo history of the documents as a component (COMP-1, UNDO-4): the history of a document
//! is kept at each save, goes with the document, or follows its name, and the histories of the
//! saved state come at the start. When the history says so, the parent gives the text of the
//! history file to the root, which writes it (COMP-3, COMP-7). The loglets are `text::loglets`:
//! their copies share their texts and their operations with the model (BUDGET-1).
pub use crate::core::shared::own_text::Kept;
use crate::core::shared::own_text::OwnText;
use crate::text::loglet::Loglet;
use crate::text::loglets::{DocLog, Loglets, SharedLog};
use crate::text::shared::Shared;
use std::collections::BTreeMap;
use std::fmt;
use std::fmt::{Debug, Formatter};

/// The most documents that the history keeps; the documents that the user changed last stay.
pub const MAX_DOCS: usize = 64;

/// The loglets of the documents, in `.zendo/db.log.json` (UNDO-4).
#[derive(Default)]
pub struct Logs {
    docs: BTreeMap<String, SharedLog>,
    /// The last write of the history file failed: the history is not on the disk (FAIL-1).
    unwritten: bool,
}

impl Debug for Logs {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.docs.keys()).finish()
    }
}

/// A message of the undo history of the documents.
#[derive(Debug)]
pub enum Msg {
    /// Keep the history of `rel`, at the time of the update.
    Put {
        rel: String,
        kept: Kept,
    },
    /// Give the history of `rel` back, when there is one (UNDO-4).
    Resume(String),
    /// The history of `rel` goes; the history of `old` is the history of `new` now.
    Remove(String),
    Rename {
        old: String,
        new: String,
    },
    /// The histories of the saved state came, at the start.
    Loaded(Box<Loglets>),
    /// The runtime wrote the history file, or `failed` to (UNDO-4, FAIL-1).
    Wrote {
        failed: bool,
    },
}

/// What the history tells its parent.
#[derive(Debug)]
pub enum Out {
    /// The history changed: the history file has to be written again, with this text, the history
    /// as a copy that shares the loglets and their texts with the model (BUDGET-1).
    Changed(OwnText),
    /// The history of the document that `Msg::Resume` asked for.
    Resume(Kept),
}

impl Logs {
    /// The stored history of the document `rel`, if it has one.
    fn resume(&self, rel: &str) -> Option<Out> {
        self.docs.get(rel).map(|doc| {
            Out::Resume(Kept {
                log: doc.log.clone(),
                text: doc.text.clone(),
            })
        })
    }

    /// The history after the message (MODEL-4). `at`: the time of the save, which the root
    /// brought (MSG-3): the history keeps it as `DocLog::at`, and the document saved first goes
    /// first.
    pub fn update(&mut self, msg: Msg, at: chrono::DateTime<chrono::Local>) -> Vec<Out> {
        let changed = match msg {
            Msg::Resume(rel) => return self.resume(&rel).into_iter().collect(),
            Msg::Put { rel, kept } => self.put(rel, kept.log, kept.text, at),
            Msg::Loaded(saved) => {
                self.loaded(*saved);
                false
            }
            Msg::Remove(rel) => self.docs.remove(&rel).is_some(),
            Msg::Wrote { failed } => {
                self.unwritten = failed;
                false
            }
            Msg::Rename { old, new } => self.rename(&old, new),
        };
        let file = || Out::Changed(OwnText::Logs(Box::new(self.view())));
        changed.then(file).into_iter().collect()
    }

    /// The history as its file shows it: a copy that shares the loglets and their texts with the
    /// model, from which the runtime makes the text of the file (VIEW-1, BUDGET-1).
    pub fn view(&self) -> Loglets {
        Loglets::of(self.docs.clone())
    }

    /// The history keeps the loglet of the document `rel` (UNDO-4, NOTE-35).
    pub fn has(&self, rel: &str) -> bool {
        self.docs.contains_key(rel)
    }

    /// The history of the document `rel`, when it has one.
    #[cfg(test)]
    pub fn get(&self, rel: &str) -> Option<&DocLog> {
        self.docs.get(rel).map(|doc| &**doc)
    }

    /// The loglet of the document `rel` and the text at its head. An empty loglet takes the
    /// document out; over MAX_DOCS, the document saved first goes. The loglet and the text that
    /// the history keeps already change nothing (UNDO-4), but while the last write of the history
    /// file failed: then the file is written again (FAIL-1). True when the history changed.
    fn put(
        &mut self,
        rel: String,
        log: Loglet,
        text: Shared,
        at: chrono::DateTime<chrono::Local>,
    ) -> bool {
        if log.is_empty() {
            return self.docs.remove(&rel).is_some();
        }
        if self
            .docs
            .get(&rel)
            .is_some_and(|doc| doc.log == log && doc.text == text && !self.unwritten)
        {
            return false;
        }
        self.docs
            .insert(rel, SharedLog::new(DocLog { text, log, at }));
        while self.docs.len() > MAX_DOCS {
            let oldest = self.docs.iter().min_by_key(|(_, d)| d.at);
            let oldest = oldest.map(|(rel, _)| rel.clone());
            oldest.map(|rel| self.docs.remove(&rel));
        }
        true
    }

    /// The histories of the saved state take the place of the history.
    fn loaded(&mut self, saved: Loglets) {
        self.docs = saved.into_docs();
    }

    /// The document `old` is `new` now. True when it had a loglet.
    fn rename(&mut self, old: &str, new: String) -> bool {
        let log = self.docs.remove(old);
        log.map(|log| self.docs.insert(new, log)).is_some()
    }
}

#[cfg(test)]
#[path = "logs_tests.rs"]
mod tests;
