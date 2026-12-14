//! The tabs of the note pane of one agent session as a component (COMP-1, MODEL-3;
//! docs/zendo/panes/tabs.md, ADR 0031): the documents with their places, the active one, and the
//! navigation history of the session (docs/zendo/panes/history.md). The active tab is the last
//! document of the session (FILES-50): each step writes the open document into it. The saved form
//! is `saved::Saved`, and the docs group holds the tabs of each session in `sessions::Sessions`.
use crate::core::shared::renamed;
use crate::setup::state::LastDoc;
use std::collections::BTreeSet;

#[path = "tabs_history.rs"]
pub mod history;
use history::{History, Went};
#[path = "tabs_saved.rs"]
pub mod saved;
#[path = "tabs_sessions.rs"]
pub mod sessions;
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

/// A message of the tabs of the agent sessions, which the docs group holds in `sessions::Sessions`.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// A message of the tabs of agent session `session`; a session with no tabs gets them.
    Of { session: usize, msg: SessionMsg },
    /// The tabs of the saved state replace the tabs of each session, at the start (TABS-13).
    Loaded(std::collections::BTreeMap<usize, saved::Saved>),
    /// A rename or a move in zendo: the tabs of the sessions `sessions`, whose checkout holds the
    /// file, follow it (TABS-14).
    Renamed {
        old: String,
        new: String,
        sessions: Vec<usize>,
    },
    /// What the runtime tells the tabs (COMP-6).
    News(News),
}

/// What the runtime tells the tabs of the agent sessions.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    /// The facts of the disk of each of `files`, the answer to the question `ticket` of the tabs
    /// of agent session `session`, and the files of the rules of git that they depend on, there or
    /// not; a session with no tabs takes nothing (TABS-21, TABS-22).
    Whose {
        session: usize,
        ticket: crate::core::shared::Ticket,
        files: whose::Files,
        facts: Vec<whose::Facts>,
        rules: Vec<std::path::PathBuf>,
    },
}

/// A message of the tabs of one session.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionMsg {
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
    Move {
        from: Option<LastDoc>,
        to: LastDoc,
        landed: Option<u32>,
    },
    /// Back, or forward, from the place `here`, past the documents of `gone` (HIST-3, HIST-7).
    Go {
        forward: bool,
        here: Option<LastDoc>,
        gone: BTreeSet<String>,
    },
    /// A rename or a move in zendo (TABS-14).
    Rename {
        old: String,
        new: String,
    },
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
    /// Ask the runtime whose files the tabs show with `ask`, and cancel the older question that
    /// it makes old (TABS-21, TABS-22, TICKET-6).
    Ask {
        ask: Cmd,
        replaced: Option<crate::core::shared::Ticket>,
    },
}

/// A command of the tabs, which the runtime does (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Tell whose file each tab of `files` shows: the question `ticket` (TABS-21, TABS-22).
    Whose {
        ticket: crate::core::shared::Ticket,
        files: whose::Files,
    },
}

/// What the tab row draws of the tabs: the path of each tab, and the active one (TABS-5, TABS-12).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct View {
    pub paths: Vec<String>,
    pub active: usize,
}

impl Tabs {
    pub fn update(&mut self, msg: SessionMsg) -> Out {
        let changed = match msg {
            SessionMsg::Sync(doc) => {
                self.sync(&doc);
                false
            }
            SessionMsg::Open(path) => self.open(&path),
            SessionMsg::Show(i) => self.show(i),
            SessionMsg::Step(by) => self.docs.len() > 1 && self.step(by),
            SessionMsg::Close => self.close(),
            SessionMsg::CloseAt(i) => self.close_at(i),
            SessionMsg::Move { from, to, landed } => {
                self.history.moved(from, to, landed);
                false
            }
            SessionMsg::Go {
                forward,
                here,
                gone,
            } => {
                return Out::Went(
                    self.history
                        .step(forward, here.as_ref(), |p| gone.contains(p)),
                );
            }
            SessionMsg::Rename { old, new } => {
                self.rename(&old, &new);
                false
            }
            SessionMsg::Whose(msg) => {
                return self
                    .whose
                    .update(msg)
                    .map_or(Out::Same, |(ticket, replaced, files)| Out::Ask {
                        ask: Cmd::Whose { ticket, files },
                        replaced,
                    });
            }
        };
        if changed { Out::Changed } else { Out::Same }
    }

    /// What the tab row draws: the path of each tab, and the active one (TABS-5, TABS-12).
    pub fn view(&self) -> View {
        View {
            paths: self.docs.iter().map(|d| d.path.clone()).collect(),
            active: self.index(),
        }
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
        if let Some(i) = self
            .docs
            .iter()
            .position(|d| d.path == doc.path)
            .filter(|i| *i != self.active)
        {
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
        let keep: Vec<bool> = self
            .docs
            .iter()
            .map(|d| seen.insert(d.path.clone()))
            .collect();
        if keep.iter().all(|k| *k) {
            return;
        }
        let mut k = keep.iter();
        self.docs.retain(|_| *k.next().unwrap_or(&true));
        let mut k = keep.iter();
        self.used.retain(|_| *k.next().unwrap_or(&true));
        self.active = active
            .and_then(|p| self.docs.iter().position(|d| d.path == p))
            .unwrap_or(0);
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
        let at = if self.docs.is_empty() {
            0
        } else {
            self.index() + 1
        };
        self.docs.insert(
            at,
            LastDoc {
                path: path.to_string(),
                ..LastDoc::default()
            },
        );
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
        let Some(i) = (0..self.docs.len())
            .filter(|i| *i != active)
            .min_by_key(|i| self.used[*i])
        else {
            return;
        };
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
        self.docs
            .iter_mut()
            .for_each(|d| d.path = renamed(&d.path, old, new));
        // The places of the history follow the rename too (HIST-8).
        self.history.rename(old, new);
    }
}

#[cfg(test)]
#[path = "tabs_tests.rs"]
mod tests;
