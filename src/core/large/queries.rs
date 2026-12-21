//! What the parent asks of the large documents: plain facts of the read view and of its owner
//! (pattern 4 of the TEA guide, COMP-2), so that the parent reads no part of their model.
use std::path::Path;

use super::LargeDocs;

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

    /// Edits of the document of the view wait for their autosave (WRITE-9).
    pub fn autosave_waits(&self) -> bool {
        self.writing()
            .is_some_and(|writing| writing.changed_since_save() && !writing.saving())
    }
}

#[cfg(test)]
#[path = "queries_tests.rs"]
mod tests;
