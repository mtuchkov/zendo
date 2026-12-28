//! The undo history of the documents and of the file tree as a component (COMP-1, UNDO-4,
//! FILES-136): for each workspace, the history of a document is kept at each save, goes with the
//! document, or follows its name; the list of the file tree keeps the actions that the library
//! tells; and the histories of the saved state come at the start. When the history says so, the parent gives the text of the
//! history file to the root, which writes it (COMP-3, COMP-7). The loglets are `text::loglets`:
//! their copies share their texts and their operations with the model (BUDGET-1).
pub use crate::core::shared::own_text::Kept;
use crate::core::shared::own_text::OwnText;
use crate::core::shared::{TreeChange, TreeEntry, Undo};
use crate::text::loglet::Loglet;
use crate::text::loglets::{DocLog, Lists, Loglets, SharedLog};
use crate::text::shared::Shared;
use std::collections::BTreeMap;
use std::fmt;
use std::fmt::{Debug, Formatter};
use std::path::Path;

/// The most documents that the history keeps; the documents that the user changed last stay.
pub const MAX_DOCS: usize = 64;

/// The most actions that the list of the file tree of a workspace keeps; the oldest go first.
pub const MAX_TREE: usize = 100;

/// The undo lists of each workspace, in `.zendo/db.log.json` (UNDO-4, FILES-136): `active` is the
/// workspace that the user works in, `editing` the document of write mode with the workspace
/// where its edits began, and `generation` the number of the last write of the file (FILES-146).
#[derive(Default)]
pub struct Logs {
    ws: BTreeMap<usize, Lists>,
    active: usize,
    editing: Option<(String, usize)>,
    generation: u64,
    /// The write that this run read at its start, and the run, by the time of that read: a write
    /// goes over that file or a file of this run (FILES-146).
    base: u64,
    run: i64,
    /// Another run of zendo wrote the file: this run writes it no more (FILES-146).
    stopped: bool,
}

impl Debug for Logs {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_map()
            .entries(
                self.ws
                    .iter()
                    .map(|(n, l)| (n, l.docs.keys().collect::<Vec<_>>())),
            )
            .finish()
    }
}

/// A message of the undo history of the documents.
#[derive(Debug)]
pub enum Msg {
    /// Keep the history of `rel`, at the time of the update, in the workspace where its edits
    /// began, else in `ws`, the workspace of the save.
    Put {
        rel: String,
        kept: Kept,
        ws: usize,
    },
    /// Give the history of `rel` back, when there is one (UNDO-4).
    Resume(String),
    /// The history of `rel` goes, with the histories of the files in it when it is a folder; the
    /// history of `old` is the history of `new` now.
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
    /// Write mode starts in the workspace `n`: the edits of the document that it resumes belong
    /// to it; a new note resumes nothing, so its saves stay in the workspace of each save (UNDO-4).
    WriteStarts(usize),
    /// The workspace `n` is closed for good: its lists go (UNDO-20).
    Close(usize),
    /// A change of the list of the file tree (FILES-136).
    Tree(TreeChange),
    /// Another run of zendo wrote the file after this run: no later write goes (FILES-146).
    Stop,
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
    /// The stored history of the document `rel` in the active workspace, if it has one: the edits
    /// of write mode on it belong to that workspace (UNDO-4).
    fn resume(&mut self, rel: &str) -> Option<Out> {
        self.editing = Some((rel.to_string(), self.active));
        self.docs_of(self.active).get(rel).map(|doc| {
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
            Msg::Put { rel, kept, ws } => {
                let began = self.editing.as_ref().filter(|(r, _)| *r == rel);
                let ws = began.map_or(ws, |(_, n)| *n);
                self.put(ws, rel, (kept.log, kept.text), at);
                true
            }
            Msg::Loaded(saved, last) => {
                self.loaded(*saved, last);
                self.run = at.timestamp_nanos_opt().unwrap_or_default();
                false
            }
            Msg::Remove(rel) => {
                // A deleted folder takes the histories of the files in it along (FILES-127).
                let gone = |key: &str| Path::new(key).starts_with(&rel);
                self.editing = self.editing.take().filter(|(r, _)| !gone(r));
                self.each(|docs| {
                    let had = docs.len();
                    docs.retain(|key, _| !gone(key));
                    docs.len() != had
                })
            }
            Msg::Rename { old, new } => {
                if let Some((rel, _)) = self.editing.as_mut().filter(|(r, _)| *r == old) {
                    rel.clone_from(&new);
                }
                self.each(|docs| rename(docs, &old, new.clone()))
            }
            Msg::WriteStarts(n) => {
                (self.active, self.editing) = (n, None);
                false
            }
            Msg::Workspace(n) => {
                self.active = n;
                false
            }
            Msg::Close(n) => self.close(n),
            Msg::Tree(change) => self.tree(change),
            Msg::Stop => {
                self.stopped = true;
                false
            }
        };
        if !changed || self.stopped {
            return Vec::new();
        }
        self.generation += 1;
        vec![Out::Changed(OwnText::Logs(Box::new(self.view())))]
    }

    /// The history as its file shows it: a copy that shares the loglets and their texts with the
    /// model, from which the runtime makes the text of the file (VIEW-1, BUDGET-1).
    pub fn view(&self) -> Loglets {
        let mut ws = self.ws.clone();
        ws.retain(|_, lists| !lists.docs.is_empty() || !lists.tree.is_empty());
        Loglets::of_workspaces(ws, (self.generation, self.base, self.run))
    }

    /// The newest action of the list of the file tree of the workspace `ws` (FILES-136).
    pub fn newest_tree(&self, ws: usize) -> Option<&TreeEntry> {
        self.ws.get(&ws)?.tree.last()
    }

    /// The history keeps a loglet of the document `rel` in some workspace: a new note does not
    /// take its name (UNDO-4, NOTE-35).
    pub fn has(&self, rel: &str) -> bool {
        self.ws.values().any(|lists| lists.docs.contains_key(rel))
    }

    /// The history of the document `rel` in the active workspace, when it has one.
    #[cfg(test)]
    pub fn get(&self, rel: &str) -> Option<&DocLog> {
        let docs = &self.ws.get(&self.active)?.docs;
        docs.get(rel).map(|doc| &**doc)
    }

    /// The loglets of the workspace `ws`.
    fn docs_of(&mut self, ws: usize) -> &mut BTreeMap<String, SharedLog> {
        &mut self.ws.entry(ws).or_default().docs
    }

    /// The loglet of the document `rel` and the text at its head, in the workspace `ws`. An empty
    /// loglet takes the document out; over MAX_DOCS, the document saved first goes.
    fn put(
        &mut self,
        ws: usize,
        rel: String,
        (log, text): (Loglet, Shared),
        at: chrono::DateTime<chrono::Local>,
    ) {
        let docs = self.docs_of(ws);
        if log.is_empty() {
            docs.remove(&rel);
            return;
        }
        docs.insert(rel, SharedLog::new(DocLog { text, log, at }));
        while docs.len() > MAX_DOCS {
            let oldest = docs.iter().min_by_key(|(_, d)| d.at);
            let oldest = oldest.map(|(rel, _)| rel.clone());
            oldest.map(|rel| docs.remove(&rel));
        }
    }

    /// The histories of the saved state take the place of the history; `last` was active at the
    /// last run (UNDO-19).
    fn loaded(&mut self, saved: Loglets, last: usize) {
        let (generation, ws) = saved.into_workspaces(last);
        (self.generation, self.ws, self.active) = (generation, ws, last);
        self.base = generation;
    }

    /// The loglets of each workspace through `change`; true when one changed. A rename or a delete
    /// in zendo reaches every workspace (TABS-14).
    fn each(&mut self, mut change: impl FnMut(&mut BTreeMap<String, SharedLog>) -> bool) -> bool {
        // Each workspace takes the change: no short cut after the first one that changed.
        let changed = self.ws.values_mut().map(|lists| change(&mut lists.docs));
        changed.filter(|changed| *changed).count() > 0
    }

    /// The lists of the workspace `n` go; the items of the trash stay to its limit (UNDO-20).
    fn close(&mut self, n: usize) -> bool {
        self.editing = self.editing.take().filter(|(_, ws)| *ws != n);
        self.ws.remove(&n).is_some()
    }

    /// A change of the list of the file tree: a new action of the workspace that did it, an action that
    /// leaves the list of any workspace, or the deletes whose items the trash dropped (FILES-136,
    /// FILES-138, FILES-144).
    fn tree(&mut self, change: TreeChange) -> bool {
        match change {
            TreeChange::Did { ws, entry } => {
                let tree = &mut self.ws.entry(ws).or_default().tree;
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
                    let in_slot = |trashed: &Path| slots.iter().any(|s| trashed.starts_with(s));
                    if let Undo::Deleted { trashed, .. } = &entry.undo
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
