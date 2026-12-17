//! What the root asks of the docs group about the work: plain answers, so that the root names no
//! field of the view of the work (COMP-2, VIEW-1). The decisions are messages of the work.
use super::Docs;

impl Docs {
    /// The delta pane is open.
    pub fn delta_open(&self) -> bool {
        self.work.view().open
    }

    /// The visit that runs counts as work (WORK-1).
    pub fn visit_counts(&self) -> bool {
        self.work.view().counts
    }
}

#[cfg(test)]
#[path = "work_queries_tests.rs"]
mod tests;
