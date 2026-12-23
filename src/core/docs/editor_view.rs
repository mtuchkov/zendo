//! The view of the editor through the docs group (COMP-1, COMP-5, VIEW-1, #290): the group draws
//! read mode of the editor of a pass with the plain facts that the root lends, and relays the
//! answers that the root needs from the window before the draw. The root names no type of the
//! editor and reads no part of its model to draw it.
use super::Docs;
use crate::core::editor::Pass;
use crate::core::shared::paint::Mark;
use crate::core::shared::theme::Theme;
use crate::text::decor::Decor;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use std::path::Path;

impl Docs {
    /// Draw read mode of the editor of the pass `pass` (DOC-10): the rows of the key `key` under
    /// the rows `head` in the text column, the line numbers of a code file, and while `active` the
    /// cursor line, the occurrences, the selection and the block cursor; the confusing source lines
    /// `review` tinted. See `Writer::draw`.
    pub fn draw(
        &self,
        f: &mut Frame,
        pass: Pass,
        areas: (Rect, Rect, bool),
        rows: (u64, &[Line<'static>]),
        style: (&Theme, &Decor),
        marks: (bool, &[usize], &[Mark]),
    ) {
        self.writer.draw(f, pass, areas, rows, style, marks);
    }

    /// The words of the document of read mode of the key `key` under `head` rows of the head, and
    /// the row of the word after the first `limit` words (DOC-10).
    pub fn read_words(&self, key: u64, head: usize, limit: usize) -> (usize, Option<usize>) {
        self.writer.read_words(key, head, limit)
    }

    /// The source lines and the version of the text that the note pane holds, while it holds the
    /// file `path` (DOC-1).
    pub fn held_lines(&self, path: &Path) -> Option<(&[String], u64)> {
        self.writer.held_lines(path)
    }

    /// The tags of the held text of the file `path` at the version `version`, from the blocks of
    /// the model while they are of it (BUDGET-1).
    pub fn held_tags(&self, path: &Path, version: u64) -> Option<Vec<String>> {
        self.writer.held_tags(path, version)
    }

    /// The hash of the lines of the held text, while no edit changed them since (BUDGET-1).
    pub fn held_hash(&self) -> Option<u64> {
        self.writer.held_hash()
    }
}

#[cfg(test)]
#[path = "editor_view_tests.rs"]
mod tests;
