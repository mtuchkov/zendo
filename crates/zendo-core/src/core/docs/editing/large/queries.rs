//! What the parent asks of the large documents: plain facts of the read view and of its owner
//! (pattern 4 of the TEA guide, COMP-2), so that the parent reads no part of their model.
use std::path::Path;

use super::steps::{in_no_file_words, settled};
use super::{Large, LargeDocs, Writing};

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

    /// Write mode is on in the document of the view, also while it waits for the scan: then esc ends
    /// it, and a letter types nothing (TABS-25).
    pub fn writes(&self) -> bool {
        let waits = self.shown_owner().is_some_and(|o| o.resume.is_some());
        waits || self.writing().is_some_and(Writing::on)
    }

    /// A save of a large document runs, or waits for a scan that runs: the exit waits for it
    /// (WRITE-7). A draft whose scan after its save failed waits for nothing (A6W-180).
    pub fn saving(&self) -> bool {
        self.owners.values().any(|owner| !settled(owner))
    }

    /// The warning of the edits of the document of the view that kept the quit once: it holds
    /// while they are in no file (WRITE-34, FAIL-4).
    pub fn warning(&self) -> Option<String> {
        let warned = self.writing().is_some_and(Writing::warned);
        let why = self.shown_owner().and_then(Large::in_no_file);
        why.filter(|_| warned)
            .map(|why| in_no_file_words(&self.shown_name(), why))
    }

    /// The times that edits of a document that closed were dropped, each with its words.
    #[cfg(test)]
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
