//! What the root asks of the docs group about the work, so that the root reads the work only
//! through the group and names no field of its view (COMP-2, VIEW-1). Most are plain answers;
//! the rows of a recap are no fact, but what the head of a note draws (VIEW-4), and the count of
//! the laid recaps is for the tests (BUDGET-1). The decisions are messages of the work.
use super::Docs;
use crate::core::shared::theme::Theme;
#[cfg(test)]
use crate::text::ink;
use ratatui::text::Line;
use std::path::Path;

impl Docs {
    /// The delta pane is open.
    pub fn delta_open(&self) -> bool {
        self.editing.delta_open()
    }

    /// The visit that runs counts as work (WORK-1).
    pub fn visit_counts(&self) -> bool {
        self.editing.visit_counts()
    }

    /// What the delta of `rel` compares with: a label, and the identity of the text, which is no
    /// hash of it (BUDGET-1). `visit` is the last visit that counted, when the state keeps one: its
    /// label, the identity of its text, and its text; `worktree` the name of the base of the
    /// worktree of the checkout of `rel` (WORK-6, WORK-15).
    pub fn delta_base_label(
        &self,
        rel: &str,
        visit: Option<(String, u64, &str)>,
        worktree: Option<String>,
    ) -> (String, u64) {
        self.editing.delta_base_label(rel, visit, worktree)
    }

    /// What the delta of `rel` compares with, as `delta_base_label` names it, and its text; no
    /// text: the read of the base waits.
    pub fn delta_base_text(
        &self,
        rel: &str,
        visit: Option<(String, u64, &str)>,
        worktree: Option<String>,
    ) -> (String, Option<String>) {
        self.editing.delta_base_text(rel, visit, worktree)
    }

    /// The rows of the recap `text` at `width`, when the work laid them, for the head of a note
    /// (VIEW-4, S81-121): the unit tests read them.
    #[cfg(test)]
    pub fn recap_rows(&self, text: &str, width: usize) -> Option<&[ink::Row]> {
        self.editing.recap_rows(text, width)
    }

    /// What the screen draws of the recap `text` at `width` in the head of a note: the rows that
    /// the work laid, in the colors of the theme `t`; no lines before (VIEW-1, VIEW-4).
    pub fn recap_lines(&self, text: &str, width: usize, t: &Theme) -> Vec<Line<'static>> {
        self.editing.recap_lines(text, width, t)
    }

    /// The recaps that the work laid so far: a test sees that a key lays none (BUDGET-1).
    #[cfg(any(test, feature = "testing"))]
    pub fn recaps_laid(&self) -> usize {
        self.editing.recaps_laid()
    }

    /// The choices of the base of a worktree so far (WORK-16): the unit tests read them.
    #[cfg(test)]
    pub(in crate::core) fn base_moves(&self) -> u64 {
        self.editing.base_moves()
    }

    /// The document of the visit that runs: the unit tests read it.
    #[cfg(test)]
    pub(in crate::core) fn visit_path(&self) -> Option<&Path> {
        self.editing.visit_path()
    }

    /// The key of the input and the rows of the last diff of the document `path` that came, which
    /// the delta pane shows; no rows: no change (VIEW-7).
    pub fn delta_diff(&self, path: &Path) -> Option<(u64, Option<usize>)> {
        self.editing.delta_diff(path)
    }
}

#[cfg(test)]
#[path = "work_queries_tests.rs"]
mod tests;
