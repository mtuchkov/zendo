//! The scans of the file tree, its views, its rows on the screen and the row of the open document
//! (FILES-4, FILES-58, FILES-90, ADR 0009).
use super::{Cmd, FileTree, Note, Open};
use crate::docs::disk::StructureNow;
use crate::docs::tree::Scanned;
use crate::docs::tree::{Kind, Row, View};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How long the hint of the view strip shows after `v` (FILES-74).
const VIEW_HINT: Duration = Duration::from_millis(2500);

impl FileTree {
    /// The moves that zendo made before this run, from the state (FILES-87).
    pub(super) fn set_own_moves(&mut self, moves: Vec<(PathBuf, PathBuf)>) {
        self.tree.set_own_moves(moves);
    }

    /// Fill the tree from the repository `root`. `notes` is a notes folder outside it (FILES-25),
    /// `worktree` the worktree of the active agent session (FILES-32). The scan to ask for.
    pub(super) fn scan(
        &mut self,
        root: &Path,
        notes: Option<PathBuf>,
        worktree: Option<PathBuf>,
    ) -> Option<Cmd> {
        self.tree.notes = notes;
        self.tree.worktree = worktree;
        self.tree.scan(root).map(Cmd::ScanTree)
    }

    /// The active agent session works in the main checkout (SESSIONS-23).
    pub(super) fn set_main_checkout(&mut self, on: bool) {
        self.tree.main_checkout = on;
    }

    /// Scan, and wait for the walk of the text files (FILES-79): for the unit tests.
    #[cfg(test)]
    pub(super) fn scan_wait(
        &mut self,
        root: &Path,
        notes: Option<PathBuf>,
        worktree: Option<PathBuf>,
    ) {
        self.tree.notes = notes;
        self.tree.worktree = worktree;
        self.tree.scan_wait(root);
    }

    /// Outside a repository: fill the tree with the files under `under` only. The scan to ask
    /// for.
    pub(super) fn scan_in(&mut self, root: &Path, under: &Path) -> Option<Cmd> {
        self.tree.scan_in(root, under).map(Cmd::ScanTree)
    }

    /// The answer to a scan of the tree (ADR 0009). True when the rows changed. The first rows
    /// of the view select the open file.
    pub(super) fn tree_scanned(
        &mut self,
        answer: Scanned,
        now: Instant,
        open: Option<&Open>,
    ) -> bool {
        self.tree_walks += 1;
        let first = self.tree.files().is_empty();
        let changed = self.tree.scanned(answer, now);
        if changed && first {
            self.reveal_current(open);
        }
        changed
    }

    /// The base of the worktree changed view of the checkout `dir` (FILES-93): whether it changed,
    /// and the scan of the changes against it, at once, when the view shows that checkout.
    pub(super) fn set_base(&mut self, dir: PathBuf, name: String) -> (bool, Option<Cmd>) {
        let root = self.tree.root.clone();
        let Some(shows) = self.tree.set_base(dir, name) else {
            return (false, None);
        };
        (
            true,
            (shows && !root.as_os_str().is_empty())
                .then(|| self.tree.scan(&root))
                .flatten()
                .map(Cmd::ScanTree),
        )
    }

    /// The saved tree view, else the structure when the repo has one, else docs.
    pub(super) fn apply_tree_view(&mut self, saved: &str, all: bool) {
        let has = self
            .tree
            .structure
            .as_ref()
            .is_some_and(|s| s.main().next().is_some());
        self.tree.view = match View::from_name(saved) {
            Some(View::Structure) if !has => View::Docs,
            Some(v) => v,
            None if all => View::Text,
            None if has => View::Structure,
            None => View::Docs,
        };
    }

    /// `project-structure.toml` as the runtime read it: the tree keeps a structure that parses,
    /// and the one that it has while it does not parse.
    pub(super) fn structure_loaded(&mut self, read: &StructureNow) {
        match &read.structure {
            Some(Ok(structure)) => self.tree.structure = Some(structure.clone()),
            Some(Err(_)) => {}
            None => self.tree.structure = None,
        }
    }

    /// The runtime made a folder. A worktree view stays: its files show the new folder when a
    /// file is in it; another view is the text view, which shows it, also while it is empty
    /// (FILES-17).
    pub(super) fn folder_made(&mut self) {
        if !self.tree.view.is_worktree() {
            self.tree.view = View::Text;
        }
    }

    /// The rows of the Notes view: the notes of the notes folder by age, under the heads Today,
    /// This week and Older (FILES-69).
    pub(super) fn set_notes(&mut self, notes: &[Note], today: chrono::NaiveDate) {
        let head = |n: &Note| match (today - n.day).num_days() {
            0 => "TODAY",
            1..=6 => "THIS WEEK",
            _ => "OLDER",
        };
        let mut rows = Vec::new();
        let mut last = "";
        for n in notes {
            if head(n) != last {
                last = head(n);
                rows.push(Row {
                    rel: PathBuf::new(),
                    name: last.to_string(),
                    depth: 0,
                    kind: Kind::Head,
                    section: false,
                });
            }
            rows.push(Row {
                rel: n.rel.clone(),
                name: n.title.clone(),
                depth: 0,
                kind: Kind::File,
                section: false,
            });
        }
        self.tree.notes_view = rows;
    }

    /// The next tick fills the tree again.
    pub(super) fn scan_again(&mut self) {
        self.tree.scanned = None;
    }

    /// The view of the tree, for a test of the files alone: the app changes it with a message.
    #[cfg(test)]
    pub(super) fn set_view(&mut self, view: View) {
        self.wheeled = None;
        self.tree.view = view;
    }

    /// `v`: the next view of the tree, from its first row, and the hint of the strip for 2.5 s
    /// (FILES-4, FILES-74). Gives the name that the state keeps.
    pub(super) fn next_view(&mut self, now: Instant) -> &'static str {
        self.wheeled = None;
        self.tree.next_view();
        self.tree.hint_until = Some(now + VIEW_HINT);
        (self.tree.sel, self.tree.scroll) = (0, 0);
        self.tree.view.name()
    }

    /// A click on a letter of the strip or a name of the hint (FILES-73).
    pub(super) fn pick_view(&mut self, view: View) -> &'static str {
        self.wheeled = None;
        self.tree.view = view;
        (self.tree.sel, self.tree.scroll) = (0, 0);
        self.first_selectable();
        view.name()
    }

    /// After a change of the view: the selection is on a row that can have it.
    pub(super) fn first_view_row(&mut self) {
        self.first_selectable();
    }

    /// A head of the Notes view is no place for the selection.
    fn first_selectable(&mut self) {
        let rows = self.tree.rows();
        if rows
            .get(self.tree.sel)
            .is_some_and(|r| r.kind == Kind::Head)
        {
            self.tree.sel = rows.iter().position(|r| r.kind != Kind::Head).unwrap_or(0);
        }
    }

    /// The selection goes to row `i` of the rows on screen.
    pub(super) fn select_row(&mut self, i: usize) {
        self.wheeled = None;
        self.tree.sel = i;
    }

    /// The wheel: the rows of the tree scroll by `n`, and the selection stays on its row, also off
    /// the screen; the next fit keeps the scroll in the rows (FILES-88, FILES-89).
    pub(super) fn scroll_tree(&mut self, up: bool, n: usize) {
        let t = &mut self.tree;
        t.scroll = if up {
            t.scroll.saturating_sub(n)
        } else {
            t.scroll + n
        };
        self.wheeled = Some(t.sel);
    }

    pub(super) fn close_filter(&mut self) {
        self.tree.find = None;
    }

    /// The wheel scrolled the selected row of the tree off the screen (FILES-90).
    pub(super) fn selection_hidden(&self) -> bool {
        let t = &self.tree;
        self.wheeled == Some(t.sel) && !(t.scroll..t.scroll + self.tree_h).contains(&t.sel)
    }

    /// The tree opens the folders above `rel`, and selects its row.
    pub(super) fn reveal(&mut self, rel: &Path) {
        self.wheeled = None;
        self.tree.reveal(rel);
    }

    /// The tree shows the row of the open document.
    pub(super) fn reveal_current(&mut self, open: Option<&Open>) {
        if let Some(rel) = self.current_in_tree(open) {
            self.wheeled = None;
            self.tree.reveal(&rel);
        }
    }

    /// The row of the open document in the tree. Outside the worktree views, a file of a worktree
    /// has the row of its place in the repository.
    pub(super) fn current_in_tree(&self, open: Option<&Open>) -> Option<PathBuf> {
        let open = open?;
        match &open.place {
            Some(place) if !self.tree.view.is_worktree() => Some(place.clone()),
            _ => Some(open.rel.clone()),
        }
    }

    /// While the tree shows: when the open document changed since the tree showed it last, the
    /// tree opens its folders and selects it (FILES-58). Not before the first scan, nor while the
    /// name filter is on.
    pub(super) fn follow_current(&mut self, open: Option<&Open>) {
        let current = open.map(|open| open.path.clone());
        // A new open document shows the selection again, once, also while the filter is on
        // (FILES-90); the wheel scrolls again after it (FILES-89).
        if self.shown_for != current {
            self.shown_for = current.clone();
            self.wheeled = None;
        }
        if self.tree.scanned.is_none() || self.tree.find.is_some() || self.followed == current {
            return;
        }
        self.followed = current;
        self.reveal_current(open);
    }

    /// The next `follow_current` shows the open document, also when it did not change: the pane
    /// opens, the session changes, a file opens (FILES-58).
    pub(super) fn follow_again(&mut self) {
        self.followed = None;
    }

    /// `[+]` in the head of the tree (FILES-57).
    pub(super) fn expand_all(&mut self) {
        self.tree.expand_all();
    }

    /// `[-]` in the head of the tree (FILES-57).
    pub(super) fn collapse_all(&mut self) {
        self.tree.collapse_all();
    }

    /// The draw of the tree: the selection stays in the `rows` rows, and in the view of `h` rows,
    /// but after a scroll by the wheel, until the selection changes or a key or a reveal of the tree
    /// comes (FILES-90).
    pub(super) fn fit_tree(&mut self, rows: usize, h: usize) {
        let t = &mut self.tree;
        t.sel = t.sel.min(rows.saturating_sub(1));
        // The view goes to the selection when it moved or a key of the tree came; the wheel
        // scrolls the rows alone (FILES-90).
        self.tree_h = h;
        let follow = self.wheeled != Some(t.sel);
        if follow {
            self.wheeled = None;
        }
        if follow && t.sel < t.scroll {
            t.scroll = t.sel;
        } else if follow && t.sel >= t.scroll + h {
            t.scroll = t.sel + 1 - h;
        }
        t.scroll = t.scroll.min(rows.saturating_sub(h));
    }
}
