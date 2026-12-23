//! The row that searches more, and the pages of dir (find-sort.md, find-pages.md): the panel asks
//! the worker for the next page and selects its first row (FIND-63 to FIND-66, FIND-74 to FIND-76).
use super::Find;
use super::msg::Out;
use super::{Cmd, FindMode, WorkerCmd};
use crate::core::shared::find_grep::{self, DirAsk};
use crate::core::shared::find_rules::Order;
use std::path::{Path, PathBuf};

impl Find {
    /// The modes whose count shows `+`: a limit of rank left them out matches (FIND-63), or the
    /// search of dir has not reached the end (FIND-65).
    pub fn cut(&self) -> [bool; 4] {
        match self.order {
            Order::Rank => self.cut,
            Order::Dir => [self.end == Some(false); 4],
        }
    }

    /// The list ends with the row that searches more (FIND-63, FIND-65).
    pub fn more(&self) -> bool {
        FindMode::ALL
            .iter()
            .position(|m| *m == self.mode)
            .is_some_and(|i| self.cut()[i])
    }

    /// The row that searches more is selected.
    pub fn on_more(&self) -> bool {
        self.more() && self.sel == self.items.len()
    }

    /// The files whose path matches in the pages of dir that came (FIND-74).
    pub fn dir_paths(&self) -> &[PathBuf] {
        &self.dir_paths
    }

    /// The index of the mode in view in `FindMode::ALL`.
    fn in_view(&self) -> usize {
        FindMode::ALL
            .iter()
            .position(|m| *m == self.mode)
            .unwrap_or(0)
    }

    /// The first page of a new query in dir: the mode in view and the size of a page; the worker
    /// takes the query of the path from the ask (FIND-62). A new query forgets the pages of the old
    /// one.
    pub(super) fn first_page(&mut self) -> Option<DirAsk> {
        self.forget_pages();
        (self.order == Order::Dir).then(|| DirAsk {
            view: self.in_view(),
            want: self.rules.page(),
        })
    }

    /// The pages of dir go: a new search, a close or an open (FIND-65).
    pub(super) fn forget_pages(&mut self) {
        (self.dir_paths, self.end, self.page_after, self.place) = (Vec::new(), None, None, 0);
    }

    /// `want` more files of the mode in view from the place where the last page ended, while the
    /// search of dir has not reached the end and does not run (FIND-66, FIND-74, FIND-75).
    pub(super) fn next_page(&mut self, want: usize) -> Vec<Out> {
        if self.order != Order::Dir || self.end != Some(false) || self.running || want == 0 {
            return Vec::new();
        }
        self.running = true;
        vec![Out::Do(Cmd::Worker(WorkerCmd::More {
            seq: self.seq,
            view: self.in_view(),
            want,
            fill: self.fill,
            place: self.place,
        }))]
    }

    /// The mode in view changes: a page that a `more` of the old mode reads stops, so that it does
    /// not read on for a mode out of view; the new mode fills its own page (FIND-75).
    pub(super) fn leave_mode(&mut self) -> Vec<Out> {
        if self.order != Order::Dir || !self.running || self.end.is_none() {
            return Vec::new();
        }
        (self.fill, self.running) = (self.fill + 1, false);
        vec![Out::Do(Cmd::Worker(WorkerCmd::Halt { fill: self.fill }))]
    }

    /// The row that searches more is opened: in rank the order dir, in dir the next page, whose
    /// first row is selected when it comes (FIND-64, FIND-66).
    pub(super) fn open_more(&mut self) -> Vec<Out> {
        if self.order == Order::Rank {
            return self.sort(Order::Dir);
        }
        let out = self.next_page(self.rules.page());
        if !out.is_empty() {
            self.page_after = Some(self.last.clone());
        }
        out
    }

    /// The list of the mode in view came: in dir a mode with less than a page before the stop fills
    /// its page, also after a mode change while a page came (FIND-75).
    pub(super) fn fill_mode(&mut self) -> Vec<Out> {
        let have = self.counts[self.in_view()];
        self.next_page(self.rules.page().saturating_sub(have))
    }

    /// The page of dir from the place `from` is the one that the model waits for: the first page of
    /// the query, or the last `more` from the place where the last page ended. A page of a `more`
    /// that a mode change stopped too late, or from another place, is dropped: the next page starts
    /// at the place of the model again, so no file is left out (FIND-74, FIND-75, TICKET-1).
    pub(super) fn awaited(&self, fill: Option<u64>, from: usize) -> bool {
        fill.is_none_or(|f| f == self.fill) && from == self.place
    }

    /// A page of dir came: its files go below the list, and the next page starts where it ended
    /// (FIND-66, FIND-74).
    pub(super) fn page_came(
        &mut self,
        (paths, hits, end): (Vec<PathBuf>, Vec<find_grep::Hit>, bool),
        to: usize,
    ) {
        self.dir_paths.extend(paths);
        self.hits.extend(hits);
        (self.end, self.place, self.running) = (Some(end), to, false);
    }

    /// The list after a page that the user asked for: the first row after the last row of the list
    /// before it, also a row that waited for its title then, is selected, or the last file when the
    /// end brought none; a row that waits for its title waits for the selection too (FIND-66,
    /// FIND-76).
    pub(super) fn select_page(&mut self, titles_wait: bool) {
        let Some(after) = self.page_after.as_ref().filter(|_| !self.running) else {
            return;
        };
        let after = after.as_ref().map(|p| self.dir_key(p));
        let first = self
            .items
            .iter()
            .position(|i| after.as_ref().is_none_or(|a| self.dir_key(&i.path) > *a));
        self.sel = match first {
            Some(i) => i,
            None if !titles_wait => self.items.len().saturating_sub(1),
            None => return,
        };
        self.page_after = None;
    }

    /// Where the file `p` sorts in dir: by the path from the root component by component, then by
    /// the whole path (FIND-62).
    fn dir_key(&self, p: &Path) -> (PathBuf, PathBuf) {
        (PathBuf::from(self.shown(p)), p.to_path_buf())
    }
}
