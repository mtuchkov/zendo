//! What the parent asks of the editor in front about the selection of read mode (COMP-2, NOTE-19,
//! PANES-34, FIND-19): plain answers from the reader and the rows of the read view. The rows are
//! the ones of the key `key` that the parent makes from the theme, the head of the note and the
//! width; while the model has no rows of that key, the answers are of no rows.
use super::Writer;
use crate::core::docs::editing::editor::reader::{drag_places, drag_text, places_text, rows_text};
use crate::core::docs::editing::editor::{Geometry, Pos};
use crate::text::rejoin::Cont;
use std::collections::HashSet;
use std::rc::Rc;

impl Writer {
    /// The rows of the read view of the key `key`, else no rows.
    pub fn read_rows(&self, key: Option<u64>) -> Rc<Geometry> {
        self.kept_rows(key).map_or_else(Rc::default, Rc::clone)
    }

    /// The rows of the read view of the key `key`, while the model has them.
    pub(super) fn kept_rows(&self, key: Option<u64>) -> Option<&Rc<Geometry>> {
        self.document()
            .filter(|d| Some(d.key()) == key)
            .map(|d| d.geometry())
    }

    /// The row `row` of the read view of the key `key` as plain text.
    pub fn read_row_text(&self, key: Option<u64>, row: usize) -> Option<&str> {
        self.kept_rows(key)?.text.get(row).map(String::as_str)
    }

    /// The row of the read view of the key `key` where the source line `line` starts.
    pub fn read_row_of_line(&self, key: Option<u64>, line: usize) -> Option<usize> {
        self.kept_rows(key)?.rows.get(line).copied()
    }

    /// The row `row` of the read view of the key `key` is a row of an annotation (DOC-19).
    pub fn read_row_is_note(&self, key: Option<u64>, row: usize) -> bool {
        self.kept_rows(key)
            .is_some_and(|rows| rows.note.get(row) == Some(&true))
    }

    /// The rows of the head above the text of the read view of the key `key`.
    pub fn read_head_rows(&self, key: Option<u64>) -> usize {
        self.kept_rows(key).map_or(0, |rows| rows.head)
    }

    /// The selected rows; without a selection, the paragraph under the cursor.
    pub fn read_selection_rows(&self, key: Option<u64>) -> (usize, usize) {
        let rows = self.read_rows(key);
        self.reader().selection_rows(&rows.text, &rows.note)
    }

    /// The text of the selection, or of the paragraph under the cursor, with no text of an
    /// annotation (DOC-19).
    pub fn read_selection_text(&self, key: Option<u64>) -> String {
        let rows = self.read_rows(key);
        self.reader()
            .selection_text(&rows.text, &rows.note, &rows.cont)
    }

    /// The text of a drag of the mouse in the read view of the key `key` from `anchor` to `head`,
    /// rows and chars, as `selection_text` gives it; `lines`: the drag selects whole lines, also in
    /// a table (PANES-43, PANES-70).
    pub fn read_drag_text(
        &self,
        key: Option<u64>,
        (anchor, head): (Pos, Pos),
        lines: bool,
    ) -> String {
        let rows = self.read_rows(key);
        drag_text((&rows.text, &rows.note, &rows.cont), anchor, head, lines)
    }

    /// The places of a drag of the mouse in the read view of the key `key` from `anchor` to `head`,
    /// in the order of the drag, as `drag_text` takes them (PANES-70, NOTE-18); none where they
    /// hold no text, as only the row of an annotation (DOC-19): the release copies nothing there.
    pub fn read_drag_places(
        &self,
        key: Option<u64>,
        (anchor, head): (Pos, Pos),
        lines: bool,
    ) -> Option<(Pos, Pos)> {
        let rows = self.read_rows(key);
        let (anchor, head) = drag_places((&rows.text, &rows.note), anchor, head, lines);
        let text = places_text((&rows.text, &rows.note, &rows.cont), anchor, head, lines);
        (!text.is_empty()).then_some((anchor, head))
    }

    /// The selection is in a table (PANES-34).
    pub fn read_selects_in_table(&self, key: Option<u64>) -> bool {
        self.reader().table(&self.read_rows(key).text).is_some()
    }

    /// The selected rows as a query of the find panel: a new line before a row that starts a source
    /// line, else a space, as FIND-19 states it; the marks of the wrap do not change it.
    pub fn read_seed(&self, key: Option<u64>) -> String {
        let rows = self.read_rows(key);
        let Some(ends) = self.reader().selection() else {
            return String::new();
        };
        let starts: HashSet<usize> = rows.rows.iter().copied().collect();
        // Each row joins the row above it with a space, whole and with its indent.
        let space = Cont {
            above: usize::MAX,
            lead: 0,
            space: true,
        };
        let cont = |r: usize| (!starts.contains(&r)).then_some(space);
        rows_text(&rows.text, &rows.note, cont, ends)
    }

    /// The first and the last source line, from 0, of the rows `a` to `b` of the read view, in the
    /// source lines `src`: of the lines that share a row, the first with text that is not the
    /// title.
    pub fn read_source_lines(
        &self,
        key: Option<u64>,
        src: &[String],
        (a, b): (usize, usize),
    ) -> (usize, usize) {
        let text_at = |i: usize| {
            src.get(i)
                .is_some_and(|l| !(l.trim().is_empty() || (i == 0 && l.starts_with("# "))))
        };
        let rows = &self.read_rows(key).rows;
        let lo = rows.iter().rposition(|r| *r <= a).unwrap_or(0);
        let row = rows.get(lo).copied().unwrap_or(0);
        let lo = (0..rows.len())
            .find(|i| rows[*i] == row && text_at(*i))
            .unwrap_or(lo);
        let hi = rows.iter().rposition(|r| *r <= b).unwrap_or(lo);
        (lo, hi)
    }
}

#[path = "writer_doc_facts.rs"]
mod doc_facts;

#[cfg(any(test, feature = "testing"))]
#[path = "writer_doc_rows.rs"]
mod doc_rows;

#[cfg(test)]
#[path = "writer_read_facts_tests.rs"]
mod tests;
