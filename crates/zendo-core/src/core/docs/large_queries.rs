//! What the root asks of the docs group about the large documents: plain answers, so that the root
//! names no type of them (COMP-2, VIEW-1). The decisions are messages of the large documents; the
//! group asks them only their queries, which give facts.
use super::Docs;
use crate::core::shared::large_draw::Draw;

impl Docs {
    /// A read view of a large document is open, also when the note pane shows another document
    /// already: the view then closes at the next fit.
    pub fn large_open(&self) -> bool {
        self.large.viewing()
    }

    /// A view of a large document is open, and the note pane shows another document: the view
    /// closes with its owner at the next fit.
    pub(super) fn view_left(&self) -> bool {
        self.large_open() && !self.large_shows()
    }

    /// The note pane shows a large document: the read view is of the current document.
    pub fn large_shows(&self) -> bool {
        self.navigation
            .current()
            .is_some_and(|path| self.large.shows(path))
    }

    /// Write mode is on in the large document that the note pane shows (DOC-32).
    pub fn large_writes(&self) -> bool {
        self.large_shows() && self.large.writes()
    }

    /// The lines of the large document that the note pane shows, once a scan that started after
    /// its last open counted them (A6W-120).
    pub fn large_lines(&self) -> Option<usize> {
        self.large_shows().then(|| self.large.counted()).flatten()
    }

    /// A save of a large document runs, or waits for a scan: the exit waits for it (WRITE-7).
    pub fn large_saving(&self) -> bool {
        self.large.saving()
    }

    /// The warning of the edits of a large document that kept the quit once, while they are in no
    /// file (WRITE-34, FAIL-4).
    pub fn large_warning(&self) -> Option<String> {
        self.large.warning()
    }

    /// Edits of the large document of the read view wait for their autosave (WRITE-9).
    pub fn large_autosave_waits(&self) -> bool {
        self.large.autosave_waits()
    }

    /// What the screen draws of the large document that the note pane shows, in `height` lines
    /// `width` columns wide.
    pub fn large_draw(&self, height: usize, width: usize) -> Option<Draw> {
        self.large_shows().then(|| self.large.draw(height, width))
    }
}
