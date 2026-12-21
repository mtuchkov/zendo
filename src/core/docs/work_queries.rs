//! What the root asks of the docs group about the work: plain answers, so that the root names no
//! field of the view of the work (COMP-2, VIEW-1). The decisions are messages of the work.
use super::Docs;
use std::path::Path;

impl Docs {
    /// The delta pane is open.
    pub fn delta_open(&self) -> bool {
        self.work.view().open
    }

    /// The visit that runs counts as work (WORK-1).
    pub fn visit_counts(&self) -> bool {
        self.work.view().counts
    }

    /// The key of the input and the rows of the last diff of the document `path` that came, which
    /// the delta pane shows; no rows: no change (VIEW-7).
    pub fn delta_diff(&self, path: &Path) -> Option<(u64, Option<usize>)> {
        self.work.diff_of(path)
    }
}

#[cfg(test)]
#[path = "work_queries_tests.rs"]
mod tests;
