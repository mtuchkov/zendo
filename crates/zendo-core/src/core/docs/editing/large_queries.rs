//! What the docs group asks of the editing group about the large documents, for the root: plain
//! answers, so that the root names no type of them (COMP-2, VIEW-1). The docs group gives the
//! document that the library has open (`open`). The decisions are messages of the large documents;
//! the group asks them only their queries, which give facts.
use super::Editing;
use crate::core::shared::large_draw::Draw;
use std::path::Path;

impl Editing {
    /// A read view of a large document is open, also when the note pane shows another document
    /// already: the view then closes at the next fit.
    pub(in crate::core::docs) fn large_viewing(&self) -> bool {
        self.large.viewing()
    }

    /// A view of a large document is open, and the note pane shows another document than `open`:
    /// the view closes with its owner at the next fit.
    pub(super) fn large_left(&self, open: Option<&Path>) -> bool {
        self.large_viewing() && !self.large_shows(open)
    }

    /// The note pane shows the large document `open`: the read view is of the open document.
    pub(in crate::core::docs) fn large_shows(&self, open: Option<&Path>) -> bool {
        open.is_some_and(|path| self.large.shows(path))
    }

    /// Write mode is on in the large document `open` that the note pane shows (DOC-32).
    pub(in crate::core::docs) fn large_writes(&self, open: Option<&Path>) -> bool {
        self.large_shows(open) && self.large.writes()
    }

    /// The lines of the large document `open` that the note pane shows, once a scan that started
    /// after its last open counted them (A6W-120).
    pub(in crate::core::docs) fn large_lines(&self, open: Option<&Path>) -> Option<usize> {
        self.large_shows(open)
            .then(|| self.large.counted())
            .flatten()
    }

    /// A save of a large document runs, or waits for a scan: the exit waits for it (WRITE-7).
    pub(in crate::core::docs) fn large_saving(&self) -> bool {
        self.large.saving()
    }

    /// The warning of the edits of a large document that kept the quit once, while they are in no
    /// file (WRITE-34, FAIL-4).
    pub(in crate::core::docs) fn large_warning(&self) -> Option<String> {
        self.large.warning()
    }

    /// Edits of the large document of the read view wait for their autosave (WRITE-9).
    pub(in crate::core::docs) fn large_autosave_waits(&self) -> bool {
        self.large.autosave_waits()
    }

    /// What the screen draws of the large document `open` that the note pane shows, in `height`
    /// lines `width` columns wide.
    pub(in crate::core::docs) fn large_draw(
        &self,
        open: Option<&Path>,
        (height, width): (usize, usize),
    ) -> Option<Draw> {
        self.large_shows(open)
            .then(|| self.large.draw(height, width))
    }
}
