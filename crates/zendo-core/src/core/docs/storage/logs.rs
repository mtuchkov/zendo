//! The undo history of the documents and of the file tree as a component (COMP-1, UNDO-4,
//! FILES-136): for each workspace, the history of a document is kept at each save, goes with the
//! document, or follows its name; the list of the file tree keeps the actions that the library
//! tells; and the histories of the saved state come at the start. When the history says so, the parent gives the text of the
//! history file to the root, which writes it (COMP-3, COMP-7). The loglets are `text::loglets`:
//! their copies share their texts and their operations with the model (BUDGET-1).
pub use crate::core::shared::own_text::Kept;
use crate::core::shared::own_text::OwnText;
use crate::core::shared::{TreeChange, TreeEntry};
use crate::text::loglet::Loglet;
use crate::text::loglets::{DocLog, Lists, Loglets, SharedLog};
use crate::text::shared::Shared;
use std::collections::BTreeMap;
use std::fmt;
use std::fmt::{Debug, Formatter};

/// The most documents that the history keeps; the documents that the user changed last stay.
pub const MAX_DOCS: usize = 64;

/// The most actions that the list of the file tree of a workspace keeps; the oldest go first.
pub const MAX_TREE: usize = 100;

/// The undo lists of each workspace, in `.zendo/db.log.json` (UNDO-4, FILES-136): `active` is the
/// workspace that the user works in, and `generation` the number of the last write of the file
/// (FILES-146).
#[derive(Default)]
pub struct Logs {
    ws: BTreeMap<usize, Lists>,
    active: usize,
    generation: u64,
    /// The loglets of the active workspace.
    docs: BTreeMap<String, SharedLog>,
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
    /// The histories of the saved state came, at the start, with the workspace that was active at
    /// the last run, which takes the loglets of a file with no workspaces (UNDO-19).
    Loaded(Box<Loglets>, usize),
    /// The user works in the workspace `n` now.
    Workspace(usize),
    /// The workspace `n` is closed for good: its lists go (UNDO-20).
    Close(usize),
    /// A change of the list of the file tree (FILES-136).
    Tree(TreeChange),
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
            Msg::Put { rel, kept } => {
                self.put(rel, kept.log, kept.text, at);
                true
            }
            Msg::Loaded(saved, last) => {
                self.loaded(*saved, last);
                false
            }
            Msg::Remove(rel) => self.each(|docs| docs.remove(&rel).is_some()),
            Msg::Rename { old, new } => self.each(|docs| rename(docs, &old, new.clone())),
            Msg::Workspace(n) => {
                self.switch(n);
                false
            }
            Msg::Close(n) => self.close(n),
            Msg::Tree(change) => self.tree(change),
        };
        if changed {
            self.generation += 1;
        }
        let file = || Out::Changed(OwnText::Logs(Box::new(self.view())));
        changed.then(file).into_iter().collect()
    }

    /// The history as its file shows it: a copy that shares the loglets and their texts with the
    /// model, from which the runtime makes the text of the file (VIEW-1, BUDGET-1).
    pub fn view(&self) -> Loglets {
        let mut ws = self.ws.clone();
        ws.entry(self.active).or_default().docs = self.docs.clone();
        ws.retain(|_, lists| !lists.docs.is_empty() || !lists.tree.is_empty());
        Loglets::of_workspaces(ws, self.generation)
    }

    /// The newest action of the list of the file tree of the active workspace (FILES-136).
    pub fn newest_tree(&self) -> Option<&TreeEntry> {
        self.ws.get(&self.active)?.tree.last()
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
    /// document out; over MAX_DOCS, the document saved first goes.
    fn put(&mut self, rel: String, log: Loglet, text: Shared, at: chrono::DateTime<chrono::Local>) {
        if log.is_empty() {
            self.docs.remove(&rel);
            return;
        }
        self.docs
            .insert(rel, SharedLog::new(DocLog { text, log, at }));
        while self.docs.len() > MAX_DOCS {
            let oldest = self.docs.iter().min_by_key(|(_, d)| d.at);
            let oldest = oldest.map(|(rel, _)| rel.clone());
            oldest.map(|rel| self.docs.remove(&rel));
        }
    }

    /// The histories of the saved state take the place of the history; `last` was active at the
    /// last run (UNDO-19).
    fn loaded(&mut self, saved: Loglets, last: usize) {
        let (generation, ws) = saved.into_workspaces(last);
        (self.generation, self.ws, self.active) = (generation, ws, last);
        self.docs = self.ws.entry(last).or_default().docs.clone();
    }

    /// The loglets of each workspace through `change`; true when one changed. A rename or a delete
    /// in zendo reaches every workspace (TABS-14).
    fn each(&mut self, mut change: impl FnMut(&mut BTreeMap<String, SharedLog>) -> bool) -> bool {
        let active = change(&mut self.docs);
        let others = self.ws.iter_mut().filter(|(n, _)| **n != self.active);
        others.fold(active, |any, (_, lists)| change(&mut lists.docs) || any)
    }

    /// The workspace `n` is active now: its loglets are at hand.
    fn switch(&mut self, n: usize) {
        let docs = std::mem::take(&mut self.docs);
        self.ws.entry(self.active).or_default().docs = docs;
        self.active = n;
        self.docs = self.ws.entry(n).or_default().docs.clone();
    }

    /// The lists of the workspace `n` go; the items of the trash stay to its limit (UNDO-20).
    fn close(&mut self, n: usize) -> bool {
        if n == self.active {
            self.docs.clear();
        }
        self.ws.remove(&n).is_some()
    }

    /// A change of the list of the file tree: a new action of the active workspace, an action that
    /// leaves the list of any workspace, or the deletes whose items the trash dropped (FILES-136,
    /// FILES-138, FILES-144).
    fn tree(&mut self, change: TreeChange) -> bool {
        match change {
            TreeChange::Did(entry) => {
                let tree = &mut self.ws.entry(self.active).or_default().tree;
                tree.push(entry);
                let over = tree.len().saturating_sub(MAX_TREE);
                tree.drain(..over);
                true
            }
            TreeChange::Remove(entry) => self.ws.values_mut().any(|lists| {
                let at = lists.tree.iter().rposition(|e| *e == entry);
                at.map(|at| lists.tree.remove(at)).is_some()
            }),
            TreeChange::Dropped(slots) => {
                let mut marked = false;
                let entries = self.ws.values_mut().flat_map(|lists| lists.tree.iter_mut());
                for entry in entries {
                    let in_slot =
                        |trashed: &std::path::Path| slots.iter().any(|s| trashed.starts_with(s));
                    if let crate::core::shared::Undo::Deleted { trashed, .. } = &entry.undo
                        && !entry.dropped
                        && in_slot(trashed)
                    {
                        entry.dropped = true;
                        marked = true;
                    }
                }
                marked
            }
        }
    }
}

/// The loglet of `old` is the loglet of `new` now. True when it had one.
fn rename(docs: &mut BTreeMap<String, SharedLog>, old: &str, new: String) -> bool {
    let log = docs.remove(old);
    log.map(|log| docs.insert(new, log)).is_some()
}

#[cfg(test)]
#[path = "logs_tests.rs"]
mod tests;
