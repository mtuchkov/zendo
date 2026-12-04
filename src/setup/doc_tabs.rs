//! The tabs of the note pane of one agent session: the documents with their places, and the active
//! one (docs/zendo/panes/tabs.md, ADR 0031). The active tab is the last document of the session
//! (FILES-50): the tick writes the open document into it.
use super::state::LastDoc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The most tabs of a session (TABS-17).
pub const MAX_TABS: usize = 12;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tabs {
    #[serde(default)]
    pub docs: Vec<LastDoc>,
    #[serde(default)]
    pub active: usize,
    /// For each tab, the time it was last made active, on the clock of `clock` (TABS-17).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    used: Vec<u64>,
    #[serde(default)]
    clock: u64,
    /// The jumps inside each document, the last at the end; they do not stay after zendo quits
    /// (JUMP-4, JUMP-5).
    #[serde(skip)]
    jumps: BTreeMap<String, Vec<Jump>>,
}

/// A jump inside a document: the place to go back to, and the line, from 1, where it landed
/// (JUMP-1, JUMP-2).
#[derive(Clone, Debug, PartialEq)]
pub struct Jump {
    pub back: LastDoc,
    pub line: u32,
}

impl Tabs {
    /// The active tab; an index past the end counts as the last tab.
    pub fn active(&self) -> Option<&LastDoc> {
        self.docs.get(self.index())
    }

    /// The index of the active tab, within the tabs.
    pub fn index(&self) -> usize {
        self.active.min(self.docs.len().saturating_sub(1))
    }

    /// The open document and its place go into the active tab, or into the tab that holds it
    /// already: no two tabs hold the same document (TABS-2, TABS-4).
    pub fn sync(&mut self, doc: &LastDoc) {
        self.dedupe();
        self.active = self.index();
        if let Some(i) = self.docs.iter().position(|d| d.path == doc.path).filter(|i| *i != self.active) {
            self.active = i;
            self.touch();
        }
        match self.docs.get_mut(self.active) {
            Some(d) => *d = doc.clone(),
            None => {
                self.docs.push(doc.clone());
                self.touch();
            }
        }
    }

    /// One tab for each document: a state file of an older zendo can hold a document twice; the
    /// first tab stays, and the active tab moves with its document.
    fn dedupe(&mut self) {
        self.used.resize(self.docs.len(), 0);
        let active = self.docs.get(self.index()).map(|d| d.path.clone());
        let mut seen = std::collections::BTreeSet::new();
        let keep: Vec<bool> = self.docs.iter().map(|d| seen.insert(d.path.clone())).collect();
        if keep.iter().all(|k| *k) {
            return;
        }
        let mut k = keep.iter();
        self.docs.retain(|_| *k.next().unwrap_or(&true));
        let mut k = keep.iter();
        self.used.retain(|_| *k.next().unwrap_or(&true));
        self.active = active.and_then(|p| self.docs.iter().position(|d| d.path == p)).unwrap_or(0);
    }

    /// The active tab was made active now (TABS-17). A state file without use times gets them.
    fn touch(&mut self) {
        self.used.resize(self.docs.len(), 0);
        self.clock += 1;
        let i = self.index();
        if let Some(u) = self.used.get_mut(i) {
            *u = self.clock;
        }
    }

    /// Make the tab `i` active. False when it is active already or does not exist (TABS-8).
    pub fn show(&mut self, i: usize) -> bool {
        if i >= self.docs.len() || i == self.index() {
            return false;
        }
        self.active = i;
        self.touch();
        true
    }

    /// A link opens `path`: the tab that shows it becomes active (TABS-2), else a new tab right of
    /// the active one (TABS-1). True for a new tab.
    pub fn open(&mut self, path: &str) -> bool {
        if let Some(i) = self.docs.iter().position(|d| d.path == path) {
            self.active = i;
            self.touch();
            return false;
        }
        self.used.resize(self.docs.len(), 0);
        let at = if self.docs.is_empty() { 0 } else { self.index() + 1 };
        self.docs.insert(at, LastDoc { path: path.to_string(), ..LastDoc::default() });
        self.used.insert(at, 0);
        self.active = at;
        self.touch();
        // A state file of an older zendo can hold more tabs.
        while self.docs.len() > MAX_TABS {
            self.evict();
        }
        true
    }

    /// Close the tab that was active the longest time ago, never the active one (TABS-17).
    fn evict(&mut self) {
        let active = self.index();
        let Some(i) = (0..self.docs.len()).filter(|i| *i != active).min_by_key(|i| self.used[*i]) else { return };
        self.docs.remove(i);
        self.used.remove(i);
        if i < active {
            self.active = active - 1;
        }
    }

    /// The next tab for `by` 1, the previous for -1, around the ends (TABS-8).
    pub fn step(&mut self, by: isize) {
        let n = self.docs.len() as isize;
        if n > 0 {
            self.active = (self.index() as isize + by).rem_euclid(n) as usize;
            self.touch();
        }
    }

    /// Close the active tab and show its right neighbour, else its left one; the last tab stays
    /// (TABS-9). True when a tab closed.
    pub fn close(&mut self) -> bool {
        if self.docs.len() < 2 {
            return false;
        }
        let i = self.index();
        self.used.resize(self.docs.len(), 0);
        self.docs.remove(i);
        self.used.remove(i);
        self.active = i.min(self.docs.len() - 1);
        self.touch();
        true
    }

    /// Close the tab `i`: the active tab as `close` does, another one with the active tab kept; the
    /// last tab stays (TABS-20). True when a tab closed.
    pub fn close_at(&mut self, i: usize) -> bool {
        let active = self.index();
        if i == active {
            return self.close();
        }
        if i >= self.docs.len() || self.docs.len() < 2 {
            return false;
        }
        self.used.resize(self.docs.len(), 0);
        self.docs.remove(i);
        self.used.remove(i);
        self.active = if i < active { active - 1 } else { active };
        true
    }

    /// A jump inside the document `back.path` (JUMP-1).
    pub fn push_jump(&mut self, jump: Jump) {
        self.jumps.entry(jump.back.path.clone()).or_default().push(jump);
    }

    /// The last jump inside `path`: its back button shows (JUMP-1).
    pub fn last_jump(&self, path: &str) -> Option<&Jump> {
        self.jumps.get(path)?.last()
    }

    /// Back from the last jump inside `path` (JUMP-2, JUMP-4).
    pub fn pop_jump(&mut self, path: &str) -> Option<Jump> {
        self.jumps.get_mut(path)?.pop()
    }

    /// A rename or a move in zendo (TABS-14).
    pub fn rename(&mut self, old: &str, new: &str) {
        self.docs.iter_mut().filter(|d| d.path == old).for_each(|d| d.path = new.to_string());
        if let Some(mut js) = self.jumps.remove(old) {
            js.iter_mut().for_each(|j| j.back.path = new.to_string());
            self.jumps.insert(new.to_string(), js);
        }
    }
}

#[cfg(test)]
#[path = "doc_tabs_tests.rs"]
mod tests;
