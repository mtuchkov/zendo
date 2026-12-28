//! What the docs group asks of the editing group about the large documents, for the root: plain
//! answers, so that the root names no type of them (COMP-2, VIEW-1). The docs group gives the
//! document that the library has open (`open`). The decisions are messages of the large documents;
//! the group asks them only their queries, which give facts.
use super::Editing;
use crate::core::shared::large_draw::Draw;
#[cfg(test)]
use crate::core::shared::large_draw::Row;
#[cfg(test)]
use std::ops::Range;
use std::path::{Path, PathBuf};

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

    /// The files of the large documents that closed and dropped edits, each time (WRITE-43).
    pub(in crate::core::docs) fn large_dropped(&self) -> &[PathBuf] {
        self.large.dropped()
    }

    /// Each large document whose edits are in no file, with why (WRITE-43).
    pub(in crate::core::docs) fn large_in_no_file(&self) -> Vec<(PathBuf, &'static str)> {
        self.large.in_no_file_all()
    }

    /// The files of the saves of large documents that the quit waits for (WRITE-41, DOC-36).
    pub(in crate::core::docs) fn large_saving_files(&self) -> Vec<PathBuf> {
        self.large.saving_files()
    }

    /// The files whose save of a large document runs: the exit names them when it gives them up
    /// (FAIL-6, DOC-36).
    pub(in crate::core::docs) fn large_saves_running(&self) -> Vec<PathBuf> {
        self.large.saves_running()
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

/// The facts of the large documents that only the unit tests read: plain answers, so that the
/// tests of the docs group and of the root read no model of the large documents (COMP-4). The
/// docs group gives the document that the library has open (`open`).
#[cfg(test)]
impl Editing {
    /// The read view of the large document `open`, while the note pane shows it.
    fn large_view_of(&self, open: Option<&Path>) -> Option<&super::large::View> {
        self.large.shown().filter(|view| open == Some(view.path()))
    }

    /// The number of the large document `open` that the note pane shows.
    pub(in crate::core::docs) fn large_doc(&self, open: Option<&Path>) -> Option<u64> {
        self.large_view_of(open).map(|view| view.doc())
    }

    /// The first line of the view of the large document `open`, and the line of its cursor.
    pub(in crate::core::docs) fn large_place(&self, open: Option<&Path>) -> Option<(usize, usize)> {
        self.large_view_of(open)
            .map(|view| (view.top(), view.row()))
    }

    /// The lines of the view of the large document `open`.
    pub(in crate::core::docs) fn large_window(&self, open: Option<&Path>) -> Option<Range<usize>> {
        self.large_view_of(open).map(|view| view.lines())
    }

    /// The rows of the `height` lines of the view from its top, with the words of the last failure
    /// of its owner.
    pub(in crate::core::docs) fn large_rows(
        &self,
        height: usize,
    ) -> Option<(Vec<Row>, Option<&str>)> {
        self.large.rows(height)
    }

    /// The large documents keep the document `doc`: its owner did not go yet.
    pub(in crate::core::docs) fn large_kept(&self, doc: u64) -> bool {
        self.large.get(doc).is_some()
    }

    /// The memory that write mode of the large document of the view holds (DOC-27).
    pub(in crate::core::docs) fn large_memory(&self) -> Option<usize> {
        self.large.writing().map(|writing| writing.memory())
    }

    /// Write mode of the large document of the view has edits that no save wrote.
    pub(in crate::core::docs) fn large_unsaved(&self) -> Option<bool> {
        self.large.writing().map(|writing| writing.unsaved())
    }

    /// Write mode of the large document of the view warned once that its edits are in no file.
    pub(in crate::core::docs) fn large_warned(&self) -> Option<bool> {
        self.large.writing().map(|writing| writing.warned())
    }

    /// The file of the large document of the view changed under the edits of write mode.
    pub(in crate::core::docs) fn large_conflict(&self) -> Option<bool> {
        self.large.writing().map(|writing| writing.conflict())
    }

    /// The draft of write mode of the large document of the view has edits.
    pub(in crate::core::docs) fn large_edited(&self) -> Option<bool> {
        self.large
            .writing()
            .map(|writing| writing.draft().edits().edited())
    }

    /// The save of write mode of the large document of the view waits for a scan.
    pub(in crate::core::docs) fn large_waits_for_scan(&self) -> Option<bool> {
        self.large.writing().map(|writing| writing.waits_for_scan())
    }
}
