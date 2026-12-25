//! What the root asks of the docs group about the large documents: plain answers, so that the root
//! names no type of them (COMP-2, VIEW-1). The editing group answers with the document that the
//! library has open; the decisions are messages of the large documents.
use super::Docs;
use crate::core::shared::large_draw::Draw;
use std::path::{Path, PathBuf};

impl Docs {
    /// The document that the library has open, which the note pane shows.
    pub(super) fn open(&self) -> Option<&Path> {
        self.navigation.current().map(PathBuf::as_path)
    }

    /// A read view of a large document is open, also when the note pane shows another document
    /// already: the view then closes at the next fit.
    pub fn large_open(&self) -> bool {
        self.editing.large_viewing()
    }

    /// The note pane shows a large document: the read view is of the current document.
    pub fn large_shows(&self) -> bool {
        self.editing.large_shows(self.open())
    }

    /// Write mode is on in the large document that the note pane shows (DOC-32).
    pub fn large_writes(&self) -> bool {
        self.editing.large_writes(self.open())
    }

    /// The lines of the large document that the note pane shows, once a scan that started after
    /// its last open counted them (A6W-120).
    pub fn large_lines(&self) -> Option<usize> {
        self.editing.large_lines(self.open())
    }

    /// A save of a large document runs, or waits for a scan: the exit waits for it (WRITE-7).
    pub fn large_saving(&self) -> bool {
        self.editing.large_saving()
    }

    /// The warning of the edits of a large document that kept the quit once, while they are in no
    /// file (WRITE-34, FAIL-4).
    pub fn large_warning(&self) -> Option<String> {
        self.editing.large_warning()
    }

    /// Edits of the large document of the read view wait for their autosave (WRITE-9).
    pub fn large_autosave_waits(&self) -> bool {
        self.editing.large_autosave_waits()
    }

    /// What the screen draws of the large document that the note pane shows, in `height` lines
    /// `width` columns wide.
    pub fn large_draw(&self, height: usize, width: usize) -> Option<Draw> {
        self.editing.large_draw(self.open(), (height, width))
    }
}
