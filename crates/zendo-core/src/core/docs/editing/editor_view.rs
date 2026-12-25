//! The view of the editor through the editing group and the docs group (COMP-1, COMP-5, VIEW-1, #290): the group draws
//! read mode and write mode of the editor of a pass with the plain facts that the root lends, and relays the
//! answers that the root needs from the window before the draw. The root names no type of the
//! editor and reads no part of its model to draw it.
use super::Editing;
use super::editor::Pass;
use crate::core::shared::paint::{Mark, Styles};
use crate::core::shared::row_span::WrittenRows;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use std::path::Path;

/// The key of the rows of write mode and the live cursor line with whether it shows as source.
type WriteKey = (u64, (usize, bool));

impl Editing {
    /// Draw read mode of the editor of the pass `pass` (DOC-10): the rows of the key `key` under
    /// the rows `head` in the text column, the line numbers of a code file, and while `active` the
    /// cursor line, the occurrences, the selection and the block cursor; the confusing source lines
    /// `review` tinted. See `Writer::draw`.
    pub(in crate::core::docs) fn draw(
        &self,
        f: &mut Frame,
        pass: Pass,
        areas: (Rect, Rect, bool),
        rows: (u64, &[Line<'static>]),
        style: Styles<'_>,
        marks: (bool, &[usize], &[Mark]),
    ) {
        let style = (style.theme, style.decor);
        self.writer.draw(f, pass, areas, rows, style, marks);
    }

    /// Draw write mode of the editor of the pass `pass` (DOC-7, DOC-10): the rows of the key and
    /// the live cursor line under the head rows, the row of the cursor as source, the selection,
    /// the occurrences, the cursor row and the confusing rows, the line numbers of a code file, the
    /// arrow of "say it here" and the cursor. See `Writer::draw_write`.
    pub(in crate::core::docs) fn draw_write(
        &self,
        f: &mut Frame,
        pass: Pass,
        areas: (Rect, Rect, Rect, bool),
        rows: (WriteKey, &[Line<'static>], Option<usize>),
        style: Styles<'_>,
        marks: (bool, &[usize], &[Mark]),
    ) {
        let style = (style.theme, style.ink, style.decor);
        self.writer.draw_write(f, pass, areas, rows, style, marks);
    }

    /// The rows of write mode of the pass for `(key, at)` under `head` rows of the head with the
    /// title on the source line `title`, on a screen of `height` rows of `width` columns: their
    /// spans, the rows in all and the row of each source line of the window (DOC-10, NOTE-32).
    pub(in crate::core::docs) fn written_rows_in(
        &self,
        pass: Pass,
        key: WriteKey,
        head: (usize, Option<usize>),
        size: (usize, usize),
    ) -> WrittenRows {
        self.writer.written_rows_in(pass, key, head, size)
    }

    /// The words of the text of write mode of the pass for `(key, at)`, and the row of the word
    /// after the first `limit` words under `head` rows of the head (DOC-10).
    pub(in crate::core::docs) fn written_words_in(
        &self,
        pass: Pass,
        key: WriteKey,
        (head, limit): (usize, usize),
    ) -> (usize, Option<usize>) {
        self.writer.written_words_in(pass, key, (head, limit))
    }

    /// The source line of the title of the text of the editor of the pass.
    pub(in crate::core::docs) fn title_line_in(&self, pass: Pass) -> Option<usize> {
        self.writer.title_line_in(pass)
    }

    /// The words of the document of read mode of the key `key` under `head` rows of the head, and
    /// the row of the word after the first `limit` words (DOC-10).
    pub(in crate::core::docs) fn read_words(
        &self,
        key: u64,
        head: usize,
        limit: usize,
    ) -> (usize, Option<usize>) {
        self.writer.read_words(key, head, limit)
    }

    /// The source lines and the version of the text that the note pane holds, while it holds the
    /// file `path` (DOC-1).
    pub(in crate::core::docs) fn held_lines(&self, path: &Path) -> Option<(&[String], u64)> {
        self.writer.held_lines(path)
    }

    /// The tags of the held text of the file `path` at the version `version`, from the blocks of
    /// the model while they are of it (BUDGET-1).
    pub(in crate::core::docs) fn held_tags(
        &self,
        path: &Path,
        version: u64,
    ) -> Option<Vec<String>> {
        self.writer.held_tags(path, version)
    }

    /// The hash of the lines of the held text, while no edit changed them since (BUDGET-1).
    pub(in crate::core::docs) fn held_hash(&self) -> Option<u64> {
        self.writer.held_hash()
    }
}
