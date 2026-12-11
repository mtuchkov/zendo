//! The row that searches more, and the pages of dir (find-sort.md, find-pages.md): the panel asks
//! the worker for the next page and selects its first row (FIND-63 to FIND-66, FIND-74 to FIND-76).
use super::Find;
use super::find_msg::Out;
use crate::core::app::{FindCmd, FindMode};
use crate::docs::find_rules::Order;
use crate::docs::grep::{self, DirAsk};
use std::path::PathBuf;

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
        FindMode::ALL.iter().position(|m| *m == self.mode).is_some_and(|i| self.cut()[i])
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
    fn view(&self) -> usize {
        FindMode::ALL.iter().position(|m| *m == self.mode).unwrap_or(0)
    }

    /// The first page of a new query in dir: the mode in view and the size of a page; the worker
    /// takes the query of the path from the ask (FIND-62). A new query forgets the pages of the old
    /// one.
    pub(in crate::core::app::find) fn first_page(&mut self) -> Option<DirAsk> {
        self.forget_pages();
        (self.order == Order::Dir).then(|| DirAsk { view: self.view(), want: self.rules.page() })
    }

    /// The pages of dir go: a new query, a close or an open, or a switch of the order that does not
    /// search (FIND-65).
    pub(in crate::core::app::find) fn forget_pages(&mut self) {
        (self.dir_paths, self.end, self.page_from) = (Vec::new(), None, None);
    }

    /// `want` more files of the mode in view, while the search of dir has not reached the end and
    /// does not run (FIND-66, FIND-75).
    pub(in crate::core::app::find) fn next_page(&mut self, want: usize) -> Vec<Out> {
        if self.order != Order::Dir || self.end != Some(false) || self.running || want == 0 {
            return Vec::new();
        }
        self.running = true;
        vec![Out::Cmd(FindCmd::More { seq: self.seq, view: self.view(), want })]
    }

    /// The row that searches more is opened: in rank the order dir, in dir the next page, whose
    /// first row is selected when it comes (FIND-64, FIND-66).
    pub(in crate::core::app::find) fn open_more(&mut self) -> Vec<Out> {
        if self.order == Order::Rank {
            return self.sort(Order::Dir);
        }
        let out = self.next_page(self.rules.page());
        if !out.is_empty() {
            self.page_from = Some(self.items.len());
        }
        out
    }

    /// The list of the mode in view came: in dir a mode with less than a page before the stop fills
    /// its page, also after a mode change while a page came (FIND-75).
    pub(in crate::core::app::find) fn fill_mode(&mut self) -> Vec<Out> {
        let have = self.counts[self.view()];
        self.next_page(self.rules.page().saturating_sub(have))
    }

    /// A page of dir came: its files go below the list (FIND-66, FIND-74).
    pub(in crate::core::app::find) fn page_came(&mut self, paths: Vec<PathBuf>, hits: Vec<grep::Hit>, end: bool) {
        self.dir_paths.extend(paths);
        self.hits.extend(hits);
        (self.end, self.running) = (Some(end), false);
    }

    /// The list after a page that the user asked for: its first row is selected, or the last file
    /// when the end brought none; a row that waits for its title waits for the selection too
    /// (FIND-66, FIND-76).
    pub(in crate::core::app::find) fn select_page(&mut self, titles_wait: bool) {
        let Some(from) = self.page_from.filter(|_| !self.running) else { return };
        if self.items.len() > from || !titles_wait {
            self.sel = if self.items.len() > from { from } else { from.saturating_sub(1) };
            self.page_from = None;
        }
    }
}
