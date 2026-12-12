//! The tabs of the note pane of one agent session as a component (COMP-1, MODEL-3;
//! docs/zendo/panes/tabs.md, ADR 0031): the documents with their places, the active one, and the
//! navigation history of the session (docs/zendo/panes/history.md). The active tab is the last
//! document of the session (FILES-50): each step writes the open document into it. The saved form
//! is `setup::doc_tabs::Tabs`.
use crate::setup::doc_tabs::Tabs as Saved;
use crate::setup::state::LastDoc;
use std::collections::BTreeSet;

#[path = "tabs_history.rs"]
pub mod history;
use history::{History, Went};
#[path = "tabs_whose.rs"]
pub mod whose;

/// The most tabs of a session (TABS-17).
pub const MAX_TABS: usize = 12;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tabs {
    docs: Vec<LastDoc>,
    active: usize,
    /// For each tab, the time it was last made active, on the clock of `clock` (TABS-17).
    used: Vec<u64>,
    clock: u64,
    /// The navigation history of the session; it stays with the tabs (HIST-1, HIST-6).
    history: History,
    /// Whose file each tab shows, as the runtime told it (TABS-21, TABS-22); not saved.
    whose: whose::Classes,
}

/// A message of the tabs.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// The open document and its place go into the active tab, or into the tab that holds it
    /// already (TABS-2, TABS-4).
    Sync(LastDoc),
    /// A link opens the document: its tab is active, else a new tab right of the active one
    /// (TABS-1, TABS-2, TABS-17).
    Open(String),
    /// The tab of this index is active (TABS-8, TABS-18).
    Show(usize),
    /// The next tab for 1, the previous for -1, around the ends (TABS-8).
    Step(isize),
    /// The active tab closes; the tab of this index closes (TABS-9, TABS-20).
    Close,
    CloseAt(usize),
    /// A move of the history from the place `from` that the user leaves to the place `to`, with
    /// the back button at the line `landed` (HIST-2, JUMP-1).
    Move { from: Option<LastDoc>, to: LastDoc, landed: Option<u32> },
    /// Back, or forward, from the place `here`, past the documents of `gone` (HIST-3, HIST-7).
    Go { forward: bool, here: Option<LastDoc>, gone: BTreeSet<String> },
    /// A rename or a move in zendo (TABS-14).
    Rename { old: String, new: String },
    /// A message of whose files the tabs show (TABS-21, TABS-22).
    Whose(whose::Msg),
}

/// What the tabs tell their parent.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// No tab opened, closed or became active.
    Same,
    /// A tab opened, closed or became active.
    Changed,
    /// Where back or forward goes, and the documents that are gone (HIST-3, HIST-7).
    Went(Went),
    /// Ask the runtime whose files the tabs show: the question `ticket`, and the older one that it
    /// makes old (TABS-21, TABS-22, TICKET-6).
    Ask { ticket: crate::core::shared::Ticket, replaced: Option<crate::core::shared::Ticket>, files: whose::Files },
}

impl From<&Saved> for Tabs {
    fn from(saved: &Saved) -> Tabs {
        let mut tabs = Tabs { docs: saved.docs.clone(), active: saved.active, used: saved.used.clone(), clock: saved.clock, history: History::from(&saved.history), whose: whose::Classes::default() };
        // The paths of an older state file that name one file are one tab (TABS-2).
        let mut seen = BTreeSet::new();
        if !tabs.docs.iter().all(|d| seen.insert(d.path.clone())) {
            tabs.dedupe();
        }
        tabs
    }
}

impl Tabs {
    pub fn update(&mut self, msg: Msg) -> Out {
        let changed = match msg {
            Msg::Sync(doc) => {
                self.sync(&doc);
                false
            }
            Msg::Open(path) => self.open(&path),
            Msg::Show(i) => self.show(i),
            Msg::Step(by) => self.docs.len() > 1 && self.step(by),
            Msg::Close => self.close(),
            Msg::CloseAt(i) => self.close_at(i),
            Msg::Move { from, to, landed } => {
                self.history.moved(from, to, landed);
                false
            }
            Msg::Go { forward, here, gone } => return Out::Went(self.history.step(forward, here.as_ref(), |p| gone.contains(p))),
            Msg::Rename { old, new } => {
                self.rename(&old, &new);
                false
            }
            Msg::Whose(msg) => return self.whose.update(msg).map_or(Out::Same, |(ticket, replaced, files)| Out::Ask { ticket, replaced, files }),
        };
        if changed { Out::Changed } else { Out::Same }
    }

    /// The tabs as the state file keeps them, with the history (TABS-13, HIST-6).
    pub fn saved(&self) -> Saved {
        Saved { docs: self.docs.clone(), active: self.active, used: self.used.clone(), clock: self.clock, history: self.history.saved() }
    }

    /// The navigation history of the session (HIST-1).
    pub fn history(&self) -> &History {
        &self.history
    }

    /// Whose file each tab shows, as far as the runtime told it (TABS-21, TABS-22).
    pub fn whose(&self) -> &whose::Classes {
        &self.whose
    }

    /// The documents of the tabs, with their places.
    pub fn docs(&self) -> &[LastDoc] {
        &self.docs
    }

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
    fn sync(&mut self, doc: &LastDoc) {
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
    fn show(&mut self, i: usize) -> bool {
        if i >= self.docs.len() || i == self.index() {
            return false;
        }
        self.active = i;
        self.touch();
        true
    }

    /// A link opens `path`: the tab that shows it becomes active (TABS-2), else a new tab right of
    /// the active one (TABS-1). True for a new tab.
    fn open(&mut self, path: &str) -> bool {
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
    fn step(&mut self, by: isize) -> bool {
        let n = self.docs.len() as isize;
        if n > 0 {
            self.active = (self.index() as isize + by).rem_euclid(n) as usize;
            self.touch();
        }
        n > 0
    }

    /// Close the active tab and show its right neighbour, else its left one; the last tab stays
    /// (TABS-9). True when a tab closed.
    fn close(&mut self) -> bool {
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
    fn close_at(&mut self, i: usize) -> bool {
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

    /// A rename or a move in zendo, of a file or of a folder that holds it (TABS-14, B4B-223).
    fn rename(&mut self, old: &str, new: &str) {
        self.docs.iter_mut().for_each(|d| d.path = renamed(&d.path, old, new));
        // The places of the history follow the rename too (HIST-8).
        self.history.rename(old, new);
    }
}

/// The path `path` after the rename of `old` to `new`, also when `old` is a folder that holds it.
pub fn renamed(path: &str, old: &str, new: &str) -> String {
    match path.strip_prefix(old) {
        Some("") => new.to_string(),
        Some(rest) if rest.starts_with('/') => format!("{new}{rest}"),
        _ => path.to_string(),
    }
}

#[cfg(test)]
#[path = "tabs_tests.rs"]
mod tests;
