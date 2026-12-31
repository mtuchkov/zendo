//! What the docs group decides of the tabs of the agent sessions with the facts of its other
//! groups: the checkout of each session, which the library knows, and the texts that are not
//! saved, which the writes know (TABS-14, TABS-17, TABS-29, TABS-32, TABS-33; ADR 0048, rule 2).
//! The root sends the event with its path; it holds no copy of these facts.
use super::{Docs, Out, editing};
use crate::core::shared::At;
use crate::core::shared::saved_tabs::Saved;
use crate::core::shared::state::LastDoc;
use crate::text::{paths::lexical, worktree};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// An event of the tabs that the docs group decides. A key is the path of a tab.
#[derive(Clone, Debug)]
pub enum TabsAct {
    /// A link opens the document `key` in agent session `session` (TABS-1, TABS-2).
    Open { session: usize, key: String },
    /// The document `key` opens in the note pane of agent session `session` (TABS-1, TABS-2).
    OfOpen { session: usize, key: String },
    /// The tabs of the saved state, and the last documents that the state file of an older zendo
    /// keeps apart (TABS-13, FILES-50).
    Loaded {
        saved: BTreeMap<usize, Saved>,
        last: BTreeMap<usize, LastDoc>,
    },
    /// A rename or a move of the file or the folder `old` to `new` (TABS-14).
    Renamed { old: PathBuf, new: PathBuf },
    /// A delete in zendo of the file or the folder `0` (TABS-33).
    Deleted(PathBuf),
}

impl Docs {
    /// The tabs take the event, with the facts of the group that it needs.
    pub(super) fn tabs_act(&mut self, act: TabsAct, at: At) -> Vec<Out> {
        match act {
            TabsAct::Open { session, key } => {
                let msg = editing::Msg::tab_open(session, key, self.unsaved_keys());
                self.tab_opens(session, msg, at)
            }
            TabsAct::OfOpen { session, key } => {
                let msg = editing::Msg::tab_of_open(session, key, self.unsaved_keys());
                self.tab_opens(session, msg, at)
            }
            // No question which file each tab holds: the start does not know the checkouts yet, and
            // the next new tab asks for all of them (TABS-29).
            TabsAct::Loaded { saved, last } => {
                self.editing_update(editing::Msg::tabs_loaded(saved, last), at)
            }
            TabsAct::Renamed { old, new } => {
                let sessions = self.holders(&old);
                let (old, new) = (self.tab_key(&old), self.tab_key(&new));
                let mut outs =
                    self.editing_update(editing::Msg::tabs_renamed(old, new, sessions), at);
                outs.push(Out::TabsRenamed);
                outs
            }
            TabsAct::Deleted(path) => {
                let msg = editing::Msg::tabs_deleted(self.tab_key(&path), self.holders(&path));
                self.editing_update(msg, at)
            }
        }
    }

    /// A move in zendo onto `target`, a file or a folder, waits while a tab at `target` or under it
    /// has text that is not saved: why, to say; none when the move can go (TABS-32).
    pub(in crate::core) fn move_blocked(&self, target: &Path) -> Option<String> {
        let has_tab = |path: &PathBuf| {
            let key = self.tab_key(path);
            let holds = |n: &usize| self.tabs_view(*n).is_some_and(|t| t.paths.contains(&key));
            self.holders(path).iter().any(holds)
        };
        let path = self
            .unsaved()
            .find(|p| p.starts_with(target) && has_tab(p))?;
        let key = self.tab_key(&path);
        Some(format!(
            "{key} has a tab with text that is not saved: save it or close it first"
        ))
    }

    /// The tabs open a document; when a new tab holds it, the runtime tells which file each tab
    /// of the session holds, as another path can name the same file (TABS-29).
    fn tab_opens(&mut self, session: usize, msg: editing::Msg, at: At) -> Vec<Out> {
        let before = self.tabs_view(session);
        let mut outs = self.editing_update(msg, at);
        let after = self.tabs_view(session);
        let new = after.is_some_and(|t| {
            let known = |p: &String| before.as_ref().is_some_and(|b| b.paths.contains(p));
            t.paths.len() > 1 && t.paths.get(t.active).is_some_and(|p| !known(p))
        });
        if new {
            outs.extend(self.ask_files(session, at));
        }
        outs
    }

    /// The question which file each tab of agent session `session` holds, in the checkout of the
    /// session (TABS-29).
    fn ask_files(&mut self, session: usize, at: At) -> Vec<Out> {
        let keys = self.tabs_view(session).unwrap_or_default().paths;
        let tab = |key: String| {
            let path = self.tab_path(session, &key);
            (key, path)
        };
        let tabs = keys.into_iter().map(tab).collect();
        self.editing_update(editing::Msg::tabs_ask_files(session, tabs), at)
    }

    /// Write mode is on in the note pane, in a document of the checkout of agent session `session`.
    pub(super) fn tab_writes(&self, session: usize) -> bool {
        (self.writing() || self.large_writes())
            && self.open().is_some_and(|p| self.holds(session, p))
    }

    /// The note pane shows a large document whose place of the open waits for its scan: until then
    /// its view is not where the tab was left (A6W-92).
    pub(super) fn large_place_waits(&self) -> bool {
        self.large_shows() && self.library_view().place.is_some()
    }

    /// While the place of the open waits, the active tab `key` of agent session `session` keeps its
    /// place; esc ends its write mode already (TABS-25).
    pub(super) fn tab_mode(&mut self, session: usize, key: &str, at: At) -> Vec<Out> {
        let ended = self
            .active_tab(session)
            .filter(|t| t.path == key && t.write);
        let Some(tab) = ended.filter(|_| !self.large_writes()).cloned() else {
            return Vec::new();
        };
        let tab = LastDoc {
            write: false,
            ..tab
        };
        self.editing_update(editing::Msg::tab_place(session, tab), at)
    }

    /// The char where the user left write mode of the open document in the active tab of agent
    /// session `session`; none when the tab was left in read mode.
    pub(super) fn large_col_of_tab(&self, session: usize) -> Option<usize> {
        let key = self.open().map(|p| self.tab_key(p))?;
        let tab = self.active_tab(session)?;
        let (_, col) = tab.text.filter(|_| tab.write && tab.path == key)?;
        Some(col)
    }

    /// The files whose text is not saved: their write runs or failed (WRITE-7).
    fn unsaved(&self) -> impl Iterator<Item = PathBuf> {
        let running = self.storage.writes_running().into_iter();
        running.chain(self.storage.writes_failed())
    }

    fn unsaved_keys(&self) -> BTreeSet<String> {
        self.unsaved().map(|p| self.tab_key(&p)).collect()
    }

    /// The path of the tab of the file `path`: in the repository without its worktree, else the
    /// whole path (TABS-6).
    fn tab_key(&self, path: &Path) -> String {
        let root = self.library_view().root;
        let path = lexical(&root.join(path));
        worktree::doc_rel(root, &path).unwrap_or_else(|| path.display().to_string())
    }

    /// The file of the tab `key` in the checkout of agent session `session` (FILES-38).
    fn tab_path(&self, session: usize, key: &str) -> PathBuf {
        let path = lexical(&self.library_view().root.join(key));
        match worktree::doc_rel(self.library_view().root, &path) {
            Some(doc) => self.checkout_of(session).join(doc),
            None => path,
        }
    }

    /// The checkout of agent session `session`: its worktree, or the main checkout while it has
    /// none (FILES-42).
    fn checkout_of(&self, session: usize) -> PathBuf {
        let root = self.library_view().root;
        let worktree = self.worktree_of(session);
        worktree.map_or_else(|| root.to_path_buf(), |wt| root.join(wt))
    }

    /// The checkout of agent session `session` holds the file or the folder `path`; a file outside
    /// the repository is in each of them (TABS-14, TABS-33).
    pub(in crate::core) fn holds(&self, session: usize, path: &Path) -> bool {
        let path = lexical(&self.library_view().root.join(path));
        let doc = worktree::doc_rel(self.library_view().root, &path);
        doc.is_none_or(|doc| self.checkout_of(session).join(doc) == path)
    }

    /// The agent sessions with tabs whose checkout holds `path`.
    fn holders(&self, path: &Path) -> Vec<usize> {
        self.tab_sessions()
            .filter(|n| self.holds(*n, path))
            .collect()
    }
}

#[cfg(test)]
#[path = "session_tabs_tests.rs"]
mod tests;
