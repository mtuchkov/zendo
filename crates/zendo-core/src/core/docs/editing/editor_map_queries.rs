//! What the root asks of the docs group, which asks the editing group, about the map between the
//! rows of read mode and the source lines (COMP-2, NOTE-28, #290): plain answers, so that the root
//! reads no rows of the editor. The rows are the ones of the key that the root makes; the editor
//! answers each from its own model.
use super::Editing;
use super::editor::Pass;
use std::path::Path;

impl Editing {
    /// The source line and char, in the lines `src`, of the place `at` of the rows of read mode of
    /// the key `key` (NOTE-28, DOC-19).
    pub(in crate::core::docs) fn read_to_source(
        &self,
        key: Option<u64>,
        src: &[String],
        at: (usize, usize),
    ) -> (usize, usize) {
        self.writer.read_to_source(key, src, at)
    }

    /// The row and char of the rows of read mode of the key `key` of the source line and char `at`
    /// of the lines `src` (NOTE-28).
    pub(in crate::core::docs) fn read_to_shown(
        &self,
        key: Option<u64>,
        src: &[String],
        at: (usize, usize),
    ) -> (usize, usize) {
        self.writer.read_to_shown(key, src, at)
    }

    /// The source lines that the rows of read mode of the key `key` are of.
    pub(in crate::core::docs) fn read_line_count(&self, key: Option<u64>) -> usize {
        self.writer.read_line_count(key)
    }

    /// The row of the read view of the pass where the mark of "say it here" is, while the mark is
    /// in the file `path` (NOTE-25).
    pub(in crate::core::docs) fn say_row_in(&self, pass: Pass, path: &Path) -> Option<usize> {
        self.writer.say_row_in(pass, path)
    }

    /// The file of the document of the read view.
    pub(in crate::core::docs) fn read_document_path(&self) -> Option<&Path> {
        self.writer.read_document_path()
    }

    /// The source line `line` of the document of the read view shows as a rendered comment of
    /// documentation (FILES-119).
    pub(in crate::core::docs) fn read_shows_comment(&self, line: usize) -> bool {
        self.writer.read_shows_comment(line)
    }

    /// The comments of documentation of the document of the read view while it is the file `path`
    /// at the version `version` of the held text: whether it has lines of comments, and the version
    /// of the text that they are of (FILES-119, FILES-120).
    pub(in crate::core::docs) fn read_comments(
        &self,
        path: &Path,
        version: u64,
    ) -> Option<(bool, Option<u64>)> {
        self.writer.read_comments(path, version)
    }
}
