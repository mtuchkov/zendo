//! What the parent asks of the editor about the map between the rows of read mode and the source
//! lines (COMP-2, NOTE-28, DOC-19, #290): plain answers from the rows of the read view and the
//! lines that the parent gives. The rows are the ones of the key `key` that the parent makes from
//! the theme, the head of the note and the width; while the model has no rows of that key, the
//! answers are of no rows. The lines stay borrowed: no answer copies them (BUDGET-1).
use super::{Pass, Writer};
use crate::core::docs::editing::editor::{say_row, source_to_shown_in};
use crate::core::shared::row_map::shown_to_source_in;
use std::path::Path;

impl Writer {
    /// The source line and char, from 0, in the lines `src`, of the place `at` of the rows of the
    /// key `key`: the decoration of a row of prose is no text, an annotation is none (NOTE-28,
    /// DOC-19).
    pub fn read_to_source(
        &self,
        key: Option<u64>,
        src: &[String],
        at: (usize, usize),
    ) -> (usize, usize) {
        let rows = self.read_rows(key);
        shown_to_source_in(&rows.text, &rows.rows, (&rows.code, &rows.note), src, at)
    }

    /// The row and char of the rows of the key `key` of the source line and char `at` of the lines
    /// `src` (NOTE-28).
    pub fn read_to_shown(
        &self,
        key: Option<u64>,
        src: &[String],
        at: (usize, usize),
    ) -> (usize, usize) {
        let rows = self.read_rows(key);
        source_to_shown_in(&rows.text, &rows.rows, (&rows.code, &rows.note), src, at)
    }

    /// The source lines that the rows of the key `key` are of; none while the model has no rows of
    /// that key.
    pub fn read_line_count(&self, key: Option<u64>) -> usize {
        self.kept_rows(key).map_or(0, |rows| rows.rows.len())
    }

    /// The row of the read view of the pass where the mark of "say it here" is, while the mark is
    /// in the file `path`: through the block of its line (NOTE-25, DOC-19).
    pub fn say_row_in(&self, pass: Pass, path: &Path) -> Option<usize> {
        let seen = self.seen(pass);
        let say = seen.say().filter(|s| s.path == path)?;
        let d = seen.document()?;
        Some(say_row(d.kept(), d.head_rows(), (say.line, say.col)))
    }

    /// The file of the document of the read view.
    pub fn read_document_path(&self) -> Option<&Path> {
        self.document().map(|d| d.path())
    }

    /// The source line `line` of the document of the read view shows as a rendered comment of
    /// documentation (FILES-119).
    pub fn read_shows_comment(&self, line: usize) -> bool {
        self.document()
            .is_some_and(|d| d.kept().shows_comment(line))
    }

    /// The comments of documentation of the document of the read view while it is the file `path`
    /// at the version `version` of the editor that holds it: whether it has lines of comments, and
    /// the version of the text that they are of (FILES-119, FILES-120).
    pub fn read_comments(&self, path: &Path, version: u64) -> Option<(bool, Option<u64>)> {
        let d = self
            .document()
            .filter(|d| d.path() == path && d.version() == Some(version))?;
        let (lines, has) = d.kept().comments();
        Some((!lines.is_empty(), has))
    }
}

#[cfg(test)]
#[path = "writer_map_facts_tests.rs"]
mod tests;
