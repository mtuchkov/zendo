//! The tabs of the note pane of one agent session: the documents with their places, and the active
//! one (docs/zendo/panes/tabs.md, ADR 0031). The active tab is the last document of the session
//! (FILES-50): the tick writes the open document into it.
use super::state::LastDoc;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tabs {
    #[serde(default)]
    pub docs: Vec<LastDoc>,
    #[serde(default)]
    pub active: usize,
}

impl Tabs {
    /// The active tab; an index past the end counts as the last tab.
    pub fn active(&self) -> Option<&LastDoc> {
        self.docs.get(self.index())
    }

    fn index(&self) -> usize {
        self.active.min(self.docs.len().saturating_sub(1))
    }

    /// The open document and its place go into the active tab (TABS-4).
    pub fn sync(&mut self, doc: &LastDoc) {
        self.active = self.index();
        match self.docs.get_mut(self.active) {
            Some(d) => *d = doc.clone(),
            None => self.docs.push(doc.clone()),
        }
    }

    /// A link opens `path`: the tab that shows it becomes active (TABS-2), else a new tab right of
    /// the active one (TABS-1). True for a new tab.
    pub fn open(&mut self, path: &str) -> bool {
        if let Some(i) = self.docs.iter().position(|d| d.path == path) {
            self.active = i;
            return false;
        }
        let at = if self.docs.is_empty() { 0 } else { self.index() + 1 };
        self.docs.insert(at, LastDoc { path: path.to_string(), ..LastDoc::default() });
        self.active = at;
        true
    }

    /// The next tab for `by` 1, the previous for -1, around the ends (TABS-8).
    pub fn step(&mut self, by: isize) {
        let n = self.docs.len() as isize;
        if n > 0 {
            self.active = (self.index() as isize + by).rem_euclid(n) as usize;
        }
    }

    /// Close the active tab and show its right neighbour, else its left one; the last tab stays
    /// (TABS-9). True when a tab closed.
    pub fn close(&mut self) -> bool {
        if self.docs.len() < 2 {
            return false;
        }
        let i = self.index();
        self.docs.remove(i);
        self.active = i.min(self.docs.len() - 1);
        true
    }

    /// A rename or a move in zendo (TABS-14).
    pub fn rename(&mut self, old: &str, new: &str) {
        self.docs.iter_mut().filter(|d| d.path == old).for_each(|d| d.path = new.to_string());
    }
}

#[cfg(test)]
#[path = "doc_tabs_tests.rs"]
mod tests;
