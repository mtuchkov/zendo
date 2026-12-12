//! The file tree of the files: the app reads the tree, and changes it only through these methods.
use super::Files;
use crate::core::app::{Cmd, Ticket};
use crate::docs::tree::Scanned;
use crate::docs::structure::Structure;
use crate::docs::notes::Note;
use crate::docs::tree::{Kind, Row, Tree, View, worktree};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// How long the hint of the view strip shows after `v` (FILES-74).
const VIEW_HINT: std::time::Duration = std::time::Duration::from_millis(2500);

impl Files {
    /// The moves that zendo made before this run, from the state (FILES-87).
    pub(super) fn set_own_moves(&mut self, moves: Vec<(PathBuf, PathBuf)>) {
        self.tree.set_own_moves(moves);
    }

    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    pub fn structure(&self) -> Option<&Structure> {
        self.tree.structure.as_ref()
    }

    /// Fill the tree from the repository `root`. `notes` is a notes folder outside it (FILES-25),
    /// `worktree` the worktree of the active agent session (FILES-32). The scan to ask for.
    pub(super) fn scan(&mut self, root: &Path, notes: Option<PathBuf>, worktree: Option<PathBuf>) -> Option<Cmd> {
        self.tree.notes = notes;
        self.tree.worktree = worktree;
        let scan = self.tree.scan(root);
        self.fill_notes_view(self.today);
        scan.map(Cmd::ScanTree)
    }

    /// The active agent session works in the main checkout (SESSIONS-23).
    pub(super) fn set_main_checkout(&mut self, on: bool) {
        self.tree.main_checkout = on;
    }

    /// Scan, and wait for the walk of the text files (FILES-79): for the unit tests.
    #[cfg(test)]
    pub(super) fn scan_wait(&mut self, root: &Path, notes: Option<PathBuf>, worktree: Option<PathBuf>) {
        self.tree.notes = notes;
        self.tree.worktree = worktree;
        self.tree.scan_wait(root);
        self.fill_notes_view(self.today);
    }

    /// The rows of the Notes view: the notes of the notes folder by age, under the heads Today,
    /// This week and Older (FILES-69).
    pub(super) fn fill_notes_view(&mut self, today: chrono::NaiveDate) {
        let head = |n: &Note| match (today - n.modified.date_naive()).num_days() {
            0 => "TODAY",
            1..=6 => "THIS WEEK",
            _ => "OLDER",
        };
        let mut rows = Vec::new();
        let mut last = "";
        for n in self.notes.value().iter().filter(|n| n.path.starts_with(&self.store.dir)) {
            if head(n) != last {
                last = head(n);
                rows.push(Row { rel: PathBuf::new(), name: last.to_string(), depth: 0, kind: Kind::Head, section: false });
            }
            let rel = n.path.strip_prefix(&self.store.root).unwrap_or(&n.path).to_path_buf();
            rows.push(Row { rel, name: n.title.clone(), depth: 0, kind: Kind::File, section: false });
        }
        self.tree.notes_view = rows;
    }

    /// Outside a repository: fill the tree with the files under `under` only. The scan to ask
    /// for.
    pub(super) fn scan_in(&mut self, root: &Path, under: &Path) -> Option<Cmd> {
        self.tree.scan_in(root, under).map(Cmd::ScanTree)
    }

    /// The time at which the tree is due for a new scan.
    pub fn tree_stale_at(&self, now: Instant) -> Option<Instant> {
        self.tree.stale_at(now)
    }

    /// The tree was never filled, or has to fill again.
    pub fn tree_stale(&self) -> bool {
        self.tree.stale()
    }

    /// The scan that the tree shows, for its source.
    pub fn tree_watched(&self) -> Option<&crate::docs::tree::Scan> {
        self.tree.watched()
    }

    /// The answer to a scan of the tree (ADR 0009). True when the rows changed. The first rows
    /// of the view select the open file.
    pub(super) fn tree_scanned(&mut self, answer: Scanned, now: Instant) -> bool {
        self.tree_walks += 1;
        let first = self.tree.files().is_empty();
        let changed = self.tree.scanned(answer, now);
        if changed && first {
            self.reveal_current();
        }
        changed
    }

    /// The number of answers of the walks of the tree: the source walks the tree again after a
    /// change of `.gitignore` or of `.git/info/exclude` (TABS-22).
    pub fn tree_walks(&self) -> u64 {
        self.tree_walks
    }

    /// The base of the worktree changed view of the checkout `dir` (FILES-93): whether it changed,
    /// and the scan of the changes against it, at once, when the view shows that checkout.
    pub(super) fn set_base(&mut self, dir: PathBuf, name: String) -> (bool, Option<Cmd>) {
        let root = self.tree.root.clone();
        let Some(shows) = self.tree.set_base(dir, name) else { return (false, None) };
        (true, (shows && !root.as_os_str().is_empty()).then(|| self.tree.scan(&root)).flatten().map(Cmd::ScanTree))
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

    /// The hint of the strip shows now (FILES-74).
    pub fn view_hint(&self, now: Instant) -> bool {
        self.tree.hint_until.is_some_and(|t| now < t)
    }

    /// The end of the hint of the strip, while it shows: the screen draws again then (VIEW-9).
    pub fn view_hint_ends_at(&self, now: Instant) -> Option<Instant> {
        self.tree.hint_until.filter(|t| now < *t)
    }

    /// After a change of the view: the selection is on a row that can have it.
    pub(super) fn first_view_row(&mut self) {
        self.first_selectable();
    }

    /// A head of the Notes view is no place for the selection.
    fn first_selectable(&mut self) {
        let rows = self.tree.rows();
        if rows.get(self.tree.sel).is_some_and(|r| r.kind == Kind::Head) {
            self.tree.sel = rows.iter().position(|r| r.kind != Kind::Head).unwrap_or(0);
        }
    }

    /// The ticket of a new ask for the marks of the tree, and the ticket of the ask that it
    /// replaces, which is cancelled (TICKET-6).
    pub(super) fn mark_ticket(&mut self) -> (Ticket, Option<Ticket>) {
        self.marks.start()
    }

    /// The files that changed since the last visit that counted, as the answer of the ask
    /// `ticket` told: they get a mark in the tree. An older answer is discarded (TICKET-1).
    pub(super) fn mark_changed(&mut self, ticket: Ticket, changed: BTreeSet<PathBuf>) {
        self.marks.resolve(ticket, changed);
    }

    /// The files with a mark in the tree (Δ).
    pub fn marked(&self) -> &BTreeSet<PathBuf> {
        self.marks.value()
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
        t.scroll = if up { t.scroll.saturating_sub(n) } else { t.scroll + n };
        self.wheeled = Some(t.sel);
    }

    /// The typing of a file name filter is on.
    pub fn filtering(&self) -> bool {
        self.tree.find.is_some()
    }

    pub(super) fn close_filter(&mut self) {
        self.tree.find = None;
    }

    /// The wheel scrolled the selected row of the tree off the screen (FILES-90).
    pub(crate) fn selection_hidden(&self) -> bool {
        let t = &self.tree;
        self.wheeled == Some(t.sel) && !(t.scroll..t.scroll + self.tree_h).contains(&t.sel)
    }

    /// The tree opens the folders above `rel`, and selects its row.
    pub(super) fn reveal(&mut self, rel: &Path) {
        self.wheeled = None;
        self.tree.reveal(rel);
    }

    /// The tree shows the row of the open document.
    pub(super) fn reveal_current(&mut self) {
        if let Some(rel) = self.current_in_tree() {
            self.wheeled = None;
            self.tree.reveal(&rel);
        }
    }

    /// The row of the open document in the tree. Outside the worktree views, a file of a worktree
    /// has the row of its place in the repository.
    pub fn current_in_tree(&self) -> Option<PathBuf> {
        let rel = self.store.rel(self.current.as_ref()?);
        let text = rel.to_string_lossy();
        match worktree::split(&text) {
            Some((_, inner)) if !self.tree.view.is_worktree() => Some(PathBuf::from(inner)),
            _ => Some(rel.to_path_buf()),
        }
    }

    /// While the tree shows: when the open document changed since the tree showed it last, the
    /// tree opens its folders and selects it (FILES-58). Not before the first scan, nor while the
    /// name filter is on.
    pub(super) fn follow_current(&mut self) {
        // A new open document shows the selection again, once, also while the filter is on
        // (FILES-90); the wheel scrolls again after it (FILES-89).
        if self.shown_for != self.current {
            self.shown_for = self.current.clone();
            self.wheeled = None;
        }
        if self.tree.scanned.is_none() || self.tree.find.is_some() || self.followed == self.current {
            return;
        }
        self.followed = self.current.clone();
        self.reveal_current();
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
