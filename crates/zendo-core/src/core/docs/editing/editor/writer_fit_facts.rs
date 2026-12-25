//! What the parent asks of the editor for the fit of the screen (COMP-2, DOC-10, DOC-25, D22-1,
//! #290): plain answers about the documents of read mode and of write mode, and the correction of
//! the view after a render of write mode. The parent makes the keys of the rows from the layout and
//! sends the changes; the editor answers from its own model.
use super::{Pass, Writer};
use crate::core::docs::editing::editor::read;
use std::path::Path;

/// A row of the rows of a document and its place in the text: a source line and the rows past its
/// first row (DOC-25).
type RowPlace = (usize, (usize, isize));

impl Writer {
    /// The key of the document of the read view: what its rows are of.
    pub fn read_document_key(&self) -> Option<u64> {
        self.document().map(|d| d.key())
    }

    /// Whether the blocks of the rows `from..to` of the body of the document of the key `key` are
    /// current; none while the document is of another key (DOC-25).
    pub fn read_rows_current(&self, key: u64, (from, to): (usize, usize)) -> Option<bool> {
        self.document()
            .filter(|d| d.key() == key)
            .map(|d| d.kept().current_in(from..to))
    }

    /// The document of the read view is the file `path`, under the key `key` or with the stamp
    /// `stamp` of its text: a change to it copies no line (D22-3, BUDGET-1).
    pub fn read_same_text(&self, key: u64, stamp: u64, path: &Path) -> bool {
        self.document()
            .is_some_and(|d| (d.key() == key || d.body() == Some(stamp)) && d.path() == path)
    }

    /// The live block of the document of write mode of the pass, while it is of the key `key`: its
    /// cursor line, and whether that line shows as source (DOC-7, MODEL-7).
    pub fn written_live_in(&self, pass: Pass, key: u64) -> Option<Option<(usize, bool)>> {
        let d = self
            .seen(pass)
            .written_document()
            .filter(|d| d.key() == key)?;
        Some(d.live().map(|l| (l.cursor, l.raw)))
    }

    /// Whether the blocks of the rows `from..to` of the document of write mode of the pass, of the
    /// key `key`, are current; none while it is of another key (DOC-25).
    pub fn written_current_in(
        &self,
        pass: Pass,
        key: u64,
        (from, to): (usize, usize),
    ) -> Option<bool> {
        self.seen(pass)
            .written_document()
            .filter(|d| d.key() == key)
            .map(|d| d.kept().current_in(from..to))
    }

    /// The row of the document of write mode of the pass that the screen keeps through a render,
    /// and its place in the text: the line of the cursor while the cursor, on the row `vrow` of the
    /// view, is on the screen of `height` rows, so that it keeps its row on the screen, else the top
    /// row of the screen; none while the screen starts in the `head` rows of the head (D22-1).
    pub fn written_anchor_in(
        &self,
        pass: Pass,
        head: usize,
        (vrow, height): (usize, usize),
    ) -> Option<RowPlace> {
        let seen = self.seen(pass);
        let (kept, scroll) = (seen.written_document()?.kept(), seen.reader().scroll());
        if (scroll..scroll + height).contains(&vrow) {
            let place = (seen.editor().row, 0);
            return Some((kept.row_of_place(place)?, place));
        }
        let row = scroll.checked_sub(head)?;
        Some((row, kept.place_of_row(row)?))
    }

    /// After a render of write mode of the pass, the view keeps the text on the screen where it
    /// was: the scroll moves by the rows that the blocks above the row `top`, which
    /// `written_anchor_in` gave before the render, gained or lost (D22-1).
    pub fn written_moved_in(&self, pass: Pass, top: Option<RowPlace>) -> Option<read::Msg> {
        let seen = self.seen(pass);
        let (row, place) = top?;
        let now = seen.written_document()?.kept().row_of_place(place)?;
        let v = seen.reader();
        Some(read::Msg::RowsMoved {
            scroll: v.scroll().saturating_add(now).saturating_sub(row),
            row: v.row(),
            anchor: v.anchor().map(|a| a.0),
        })
    }
}

#[cfg(test)]
#[path = "writer_fit_facts_tests.rs"]
mod tests;
