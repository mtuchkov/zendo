//! How a tab of a session closes: the limit of 12, the close of the active tab or of another, a
//! delete in zendo, and a second path of one file (docs/zendo/panes/tab-lifecycle.md, TABS-9,
//! TABS-17, TABS-20, TABS-29, TABS-33).
use super::{LastDoc, Tabs};
use crate::core::shared::renamed;

impl Tabs {
    /// Close the tab that was active the longest time ago, never the active one and never one whose
    /// text is not saved (TABS-17). With no such tab, none closes.
    pub(super) fn evict(&mut self) {
        let active = self.index();
        let Some(i) = (0..self.docs.len())
            .filter(|i| *i != active && !self.unsaved.contains(&self.docs[*i].path))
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

    /// The tab `key` holds the file `file`. Where another tab holds that file, the tab `key` closes
    /// and that tab is active in its place when `key` was (TABS-29). True when a tab closed.
    pub(super) fn file(&mut self, key: String, file: Option<String>) -> bool {
        let Some(file) = file else {
            self.files.remove(&key);
            return false;
        };
        let held = |p: &String| self.files.get(p) == Some(&file);
        let other = self
            .docs
            .iter()
            .position(|d| d.path != key && held(&d.path));
        let at = self.docs.iter().position(|d| d.path == key);
        let (Some(other), Some(at)) = (other, at) else {
            self.files.insert(key, file);
            return false;
        };
        let active = self.index() == at;
        self.close_at(at);
        if active {
            self.active = if other > at { other - 1 } else { other };
            self.touch();
        }
        true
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
