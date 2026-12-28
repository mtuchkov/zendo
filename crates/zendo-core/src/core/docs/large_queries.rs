//! What the root asks of the docs group about the large documents: plain answers, so that the root
//! names no type of them (COMP-2, VIEW-1). The editing group answers with the document that the
//! library has open; the decisions are messages of the large documents.
use super::Docs;
use crate::core::shared::large_draw::Draw;
#[cfg(test)]
use crate::core::shared::large_draw::Row;
#[cfg(test)]
use std::ops::Range;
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

    /// The files of the large documents that closed and dropped edits, each time (WRITE-43).
    pub fn large_dropped(&self) -> &[PathBuf] {
        self.editing.large_dropped()
    }

    /// Each large document whose edits are in no file, with why (WRITE-43).
    pub fn large_in_no_file(&self) -> Vec<(PathBuf, &'static str)> {
        self.editing.large_in_no_file()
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

/// The facts of the large documents that only the unit tests read (COMP-4): plain answers of the
/// editing group, with the document that the library has open.
#[cfg(test)]
impl Docs {
    /// The number of the large document that the note pane shows, while it is the current
    /// document.
    pub(in crate::core) fn large_doc(&self) -> Option<u64> {
        self.editing.large_doc(self.open())
    }

    /// The first line of the view of the large document that the note pane shows, and the line of
    /// its cursor.
    pub(in crate::core) fn large_place(&self) -> Option<(usize, usize)> {
        self.editing.large_place(self.open())
    }

    /// The lines of the view of the large document that the note pane shows.
    pub(in crate::core) fn large_window(&self) -> Option<Range<usize>> {
        self.editing.large_window(self.open())
    }

    /// The rows of the `height` lines of the view of a large document from its top, with the
    /// words of the last failure of its owner.
    pub(in crate::core) fn large_rows(&self, height: usize) -> Option<(Vec<Row>, Option<&str>)> {
        self.editing.large_rows(height)
    }

    /// The large documents keep the document `doc`.
    pub(in crate::core) fn large_kept(&self, doc: u64) -> bool {
        self.editing.large_kept(doc)
    }

    /// The memory that write mode of the large document of the view holds (DOC-27).
    pub(in crate::core) fn large_memory(&self) -> Option<usize> {
        self.editing.large_memory()
    }

    /// Write mode of the large document of the view has edits that no save wrote.
    pub(in crate::core) fn large_unsaved(&self) -> Option<bool> {
        self.editing.large_unsaved()
    }

    /// Write mode of the large document of the view warned once that its edits are in no file.
    pub(in crate::core) fn large_warned(&self) -> Option<bool> {
        self.editing.large_warned()
    }

    /// The file of the large document of the view changed under the edits of write mode.
    pub(in crate::core) fn large_conflict(&self) -> Option<bool> {
        self.editing.large_conflict()
    }

    /// The draft of write mode of the large document of the view has edits.
    pub(in crate::core) fn large_edited(&self) -> Option<bool> {
        self.editing.large_edited()
    }

    /// The save of write mode of the large document of the view waits for a scan.
    pub(in crate::core) fn large_waits_for_scan(&self) -> Option<bool> {
        self.editing.large_waits_for_scan()
    }
}
