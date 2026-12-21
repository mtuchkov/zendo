//! What the parent asks of the large documents: plain facts of the read view and of its owner
//! (pattern 4 of the TEA guide, COMP-2), so that the parent reads no part of their model.
use std::path::Path;

use super::steps::settled;
use super::{LargeDocs, Writing};

impl LargeDocs {
    /// A read view is open.
    pub fn viewing(&self) -> bool {
        self.view.is_some()
    }

    /// The read view is open on the file `path`.
    pub fn shows(&self, path: &Path) -> bool {
        self.view.as_ref().is_some_and(|view| view.path() == path)
    }

    /// The lines of the document of the view, once a scan that started after its last open
    /// counted them (A6W-120).
    pub fn counted(&self) -> Option<usize> {
        self.shown_owner()?.counted()
    }

    /// Write mode is on in the document of the view.
    pub fn writes(&self) -> bool {
        self.writing().is_some_and(Writing::on)
    }

    /// A save of a large document runs, or waits for a scan that runs: the exit waits for it
    /// (WRITE-7). A draft whose scan after its save failed waits for nothing (A6W-180).
    pub fn saving(&self) -> bool {
        self.owners.values().any(|owner| !settled(owner))
    }

    /// The times that edits of a document that closed were dropped, each with its words.
    pub fn drops(&self) -> u64 {
        self.drops
    }

    /// Edits of the document of the view wait for their autosave (WRITE-9).
    pub fn autosave_waits(&self) -> bool {
        self.writing()
            .is_some_and(|writing| writing.changed_since_save() && !writing.saving())
    }
}

#[cfg(test)]
#[path = "queries_tests.rs"]
mod tests;
