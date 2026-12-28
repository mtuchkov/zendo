//! The tabs of the note pane of one agent session as a component (COMP-1, MODEL-3;
//! docs/zendo/panes/tabs.md, ADR 0031): the documents with their places, the active one, and the
//! navigation history of the session (docs/zendo/panes/history.md). A tab keeps the path that it
//! opened with; the note pane shows the active tab, and the tab takes only the place of its own
//! document (TABS-24, ADR 0054). The active tab is the last document of the session (FILES-50).
//! The saved form is `saved::Saved`, and the editing group holds the tabs of each session
//! (`editing::tabs_feed`).
use crate::core::shared::renamed;
use crate::core::shared::state::LastDoc;
pub use crate::core::shared::tab_row::TabsView as View;
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::core::docs) mod history;
pub use crate::core::shared::tabs_io::{Cmd, News, Out};
use history::History;
mod news;
pub(in crate::core::docs) use news::for_session;
mod life;
pub(in crate::core::docs) mod saved;
pub(in crate::core::docs) mod whose;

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
    /// The tabs whose text is not saved, as the parent told it last: no limit closes them
    /// (TABS-17); not saved.
    unsaved: BTreeSet<String>,
    /// Which file each tab holds, as the runtime told it: two tabs of one file are one (TABS-29);
    /// not saved.
    files: BTreeMap<String, String>,
}

/// A message of the tabs of the agent sessions, which the editing group routes
/// (`editing::tabs_feed`).
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// A message of the tabs of agent session `session`; a session with no tabs gets them.
    Of { session: usize, msg: SessionMsg },
    /// The tabs of the saved state replace the tabs of each session, at the start (TABS-13).
    Loaded(BTreeMap<usize, saved::Saved>),
    /// A rename or a move in zendo: the tabs of the sessions `sessions`, whose checkout holds the
    /// file, follow it (TABS-14).
    Renamed {
        old: String,
        new: String,
        sessions: Vec<usize>,
    },
    /// A delete in zendo of the file or the folder `key`: the tabs of the sessions `sessions`,
    /// whose checkout holds it, close the tabs of its files (TABS-33).
    Deleted { key: String, sessions: Vec<usize> },
    /// What the runtime tells the tabs (COMP-6).
    News(News),
    /// The note pane shows the document `path` of agent session `session`: the active tab takes
    /// its place in read mode when it is the document of that tab (TABS-24, TABS-25). The docs
    /// group decides it.
    Shown { session: usize, path: String },
    /// The user opens the document `path` in agent session `session`: the tab that holds it
    /// becomes active, at its place, else a new tab right of the active one (TABS-1, TABS-2). The
    /// docs group decides it.
    OfOpen { session: usize, path: String },
}

/// A message of the tabs of one session.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionMsg {
    /// The place of the document on the screen: the active tab takes it when the document is its
    /// own; with no tab, the document is the first tab (TABS-1, TABS-24, TABS-25).
    Place(LastDoc),
    /// The user leaves the active tab in write mode: it comes back in write mode (TABS-11,
    /// TABS-25).
    LeftWriting,
    /// The paths of the tabs whose text is not saved now: no limit closes them (TABS-17).
    Unsaved(BTreeSet<String>),
    /// The tab `key` holds the file `file`, as the runtime told it; none: it is not there. A tab
    /// of another path that holds the same file takes its place (TABS-29).
    File {
        key: String,
        file: Option<String>,
    },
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
    /// A delete in zendo of the file or the folder `0`: the tabs of its files close, but the last
    /// tab, which says that its file is not there (TABS-33).
    Delete(String),
    /// A message of whose files the tabs show (TABS-21, TABS-22).
    Whose(whose::Msg),
}

impl Tabs {
    pub fn update(&mut self, msg: SessionMsg) -> Out {
        let changed = match msg {
            SessionMsg::Place(doc) => self.place(doc),
            SessionMsg::Unsaved(paths) => {
                self.unsaved = paths;
                false
            }
            SessionMsg::File { key, file } => self.file(key, file),
            SessionMsg::LeftWriting => {
                let i = self.index();
                self.docs
                    .get_mut(i)
                    .into_iter()
                    .for_each(|d| d.write = true);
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
            SessionMsg::Delete(key) => self.delete(&key),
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

    /// The place of the document on the screen goes into the active tab when the tab holds that
    /// document; the path of no tab changes (TABS-24). With no tab, the document is the first tab
    /// (TABS-1). True for a new tab.
    fn place(&mut self, doc: LastDoc) -> bool {
        if self.docs.is_empty() {
            self.docs.push(doc);
            self.touch();
            return true;
        }
        let i = self.index();
        if let Some(d) = self.docs.get_mut(i).filter(|d| d.path == doc.path) {
            *d = doc;
        }
        false
    }

    /// One tab for each document: a state file of an older zendo can hold a document twice; the
    /// first tab stays, and the active tab moves with its document.
    fn dedupe(&mut self) {
        self.used.resize(self.docs.len(), 0);
        let active = self.docs.get(self.index()).map(|d| d.path.clone());
        let mut seen = BTreeSet::new();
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
        // A state file of an older zendo can hold more tabs; tabs with unsaved text stay.
        while self.docs.len() > MAX_TABS {
            let n = self.docs.len();
            self.evict();
            if self.docs.len() == n {
                break;
            }
        }
        true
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

    /// A rename or a move in zendo, of a file or of a folder that holds it (TABS-14, B4B-223). A
    /// tab on the new path, whose file was not there, closes (TABS-32).
    fn rename(&mut self, old: &str, new: &str) {
        self.close_taken(old, new);
        self.docs
            .iter_mut()
            .for_each(|d| d.path = renamed(&d.path, old, new));
        self.files.retain(|key, _| renamed(key, old, new) == *key);
        // The places of the history follow the rename too (HIST-8).
        self.history.rename(old, new);
    }
}

#[cfg(test)]
#[path = "tabs_tests.rs"]
mod tests;
