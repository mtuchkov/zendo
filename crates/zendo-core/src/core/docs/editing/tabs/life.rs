//! How a tab of a session closes: the limit of 12, the close of the active tab or of another, a
//! delete in zendo, and a second path of one file (docs/zendo/panes/tab-lifecycle.md, TABS-9,
//! TABS-17, TABS-20, TABS-29, TABS-33).
use super::{Cmd, LastDoc, Out, Tabs};
use crate::core::shared::renamed;
use std::collections::BTreeSet;
use std::path::PathBuf;

impl Tabs {
    /// Close the tab that was active the longest time ago, never the active one and never one whose
    /// text is not saved (TABS-17). With no such tab, none closes.
    pub(super) fn evict(&mut self, unsaved: &BTreeSet<String>) {
        let active = self.index();
        let Some(i) = (0..self.docs.len())
            .filter(|i| *i != active && !unsaved.contains(&self.docs[*i].path))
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

    /// Close the active tab and show its right neighbour, else its left one; the last tab stays
    /// (TABS-9). True when a tab closed.
    pub(super) fn close(&mut self) -> bool {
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
    pub(super) fn close_at(&mut self, i: usize) -> bool {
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

    /// The document `path` opens in the note pane: its tab becomes active and tells its place, else
    /// a new tab holds it. With no tab, the document gets the first one when it shows; the active
    /// tab stays as it is (TABS-1, TABS-2).
    pub(super) fn of_open(&mut self, path: &str, unsaved: &BTreeSet<String>) -> Out {
        if self.active().is_none_or(|d| d.path == path) {
            return Out::Same;
        }
        if self.open(path, unsaved) {
            return Out::Changed;
        }
        self.active().cloned().map_or(Out::Same, Out::Shown)
    }

    /// The question which file each of `tabs` holds, with the ticket of the question that it makes
    /// old (TABS-29, TICKET-6).
    pub(super) fn ask_files(&mut self, tabs: Vec<(String, PathBuf)>) -> Out {
        let (ticket, replaced) = self.same.start();
        let ask = Cmd::Files { ticket, tabs };
        Out::Ask { ask, replaced }
    }

    /// The tabs hold the files `files`, all of one look: of two tabs of one file the one that opened
    /// since the last answer closes, else the right one; the other is active in its place when it
    /// was (TABS-29). True when a tab closed.
    pub(super) fn merge(&mut self, files: &[(String, Option<String>)]) -> bool {
        let file = |d: &LastDoc| {
            let found = files.iter().find(|(path, _)| *path == d.path);
            found.and_then(|(_, file)| file.clone())
        };
        let mut changed = false;
        while let Some((left, right)) = pair(&self.docs.iter().map(file).collect::<Vec<_>>()) {
            let new = |i: usize| self.fresh.contains_key(&self.docs[i].path);
            let (stays, goes) = if new(left) && !new(right) {
                (right, left)
            } else {
                (left, right)
            };
            self.replace(goes, stays);
            changed = true;
        }
        self.fresh.clear();
        changed
    }

    /// The tab `goes` closes, and the tab `stays` of the same file takes its part: also its place,
    /// when the open named one or the user writes there already (TABS-2, TABS-25).
    fn replace(&mut self, goes: usize, stays: usize) {
        let active = goes == self.index();
        let at = self.docs[goes].clone();
        if active && (at.write || self.fresh.get(&at.path) == Some(&true)) {
            let doc = &mut self.docs[stays];
            doc.write |= at.write;
            (doc.scroll, doc.row, doc.col) = (at.scroll, at.row, at.col);
            (doc.text, doc.anchor) = (at.text, at.anchor);
        }
        self.close_at(goes);
        if active {
            self.active = if goes < stays { stays - 1 } else { stays };
            self.touch();
        }
    }

    /// A delete in zendo of the file or the folder `key`: the tabs of its files close, the active
    /// tab moves to a neighbour that stays, and the last tab stays (TABS-33, TABS-9). True when a
    /// tab closed.
    pub(super) fn delete(&mut self, key: &str) -> bool {
        let gone = |d: &LastDoc| d.path == key || d.path.starts_with(&format!("{key}/"));
        let mut changed = false;
        while self.docs.len() > 1 {
            let Some(i) = self.docs.iter().rposition(gone) else {
                break;
            };
            changed |= self.close_at(i);
        }
        changed
    }

    /// Before a rename or a move in zendo of `old` to `new`: each tab that did not move and whose
    /// path a moved tab takes closes; where it was the active tab, the moved tab is active
    /// (TABS-32).
    pub(super) fn close_taken(&mut self, old: &str, new: &str) {
        if self.docs.is_empty() {
            return;
        }
        let paths: Vec<String> = self.docs.iter().map(|d| d.path.clone()).collect();
        let to: Vec<String> = paths.iter().map(|p| renamed(p, old, new)).collect();
        let moved = |i: usize| paths[i] != to[i];
        let taken = |i: usize| !moved(i) && (0..paths.len()).any(|j| moved(j) && to[j] == to[i]);
        let active = self.index();
        let mover = |i: usize| (0..paths.len()).find(|j| moved(*j) && to[*j] == to[i]);
        let next = if taken(active) {
            mover(active)
        } else {
            Some(active)
        };
        let keep: Vec<bool> = (0..paths.len()).map(|i| !taken(i)).collect();
        if keep.iter().all(|k| *k) {
            return;
        }
        self.used.resize(self.docs.len(), 0);
        let at = next.map(|n| keep[..n].iter().filter(|k| **k).count());
        let mut k = keep.iter();
        self.docs.retain(|_| *k.next().unwrap_or(&true));
        let mut k = keep.iter();
        self.used.retain(|_| *k.next().unwrap_or(&true));
        self.active = at.unwrap_or(0);
    }
}

/// The first two of `files` that are one file, the left one first; a file that is not there is
/// no other file (TABS-29).
fn pair(files: &[Option<String>]) -> Option<(usize, usize)> {
    files.iter().enumerate().find_map(|(right, file)| {
        let left = files[..right]
            .iter()
            .position(|f| f.is_some() && f == file)?;
        Some((left, right))
    })
}
