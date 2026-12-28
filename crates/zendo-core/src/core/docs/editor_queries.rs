//! What the root asks of the docs group about the editor in front, to decide: plain answers, so that
//! the root reads no type of the editor and no reader of it (COMP-2, VIEW-1, #290). The editor
//! answers each from its own model; the decisions are messages of the editor. Each answer that has a
//! form for one pass is that form for the pass in front (`editor_pass_queries.rs`).
use super::Docs;
use crate::core::shared::state::LastDoc;
use crate::text::select;
use chrono::{DateTime, Local};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Two cells of the read view, a column and a row each.
type Ends = ((usize, usize), (usize, usize));

impl Docs {
    /// The editor in front is in write mode (ACTIVE-2).
    pub fn writing(&self) -> bool {
        self.editing.writing()
    }

    /// A float with a new note is open (FLOAT-1).
    pub fn float_open(&self) -> bool {
        self.editing.float_open()
    }

    /// The open float shows the error that turned the notes off (PROFILE-16).
    pub fn float_failed(&self) -> bool {
        self.editing.float_failed()
    }

    /// The file of the text of the editor in front; none before the first save of a new note.
    pub fn edit_path(&self) -> Option<&PathBuf> {
        self.editing.edit_path()
    }

    /// The question before the undo of an external change is open (UNDO-12).
    pub fn asks_external(&self) -> bool {
        self.editing.asks_external()
    }

    /// When the user opened the float that is open (FLOAT-7, FLOAT-19).
    pub fn float_opened(&self) -> Option<DateTime<Local>> {
        self.editing.float_opened()
    }

    /// The thread that answers at the mark of "say it here", while the mark is on.
    pub fn say_key(&self) -> Option<&str> {
        self.editing.say_key()
    }

    /// The first row of the screen of the editor in front.
    pub fn read_scroll(&self) -> usize {
        self.editing.read_scroll()
    }

    /// The read cursor of the editor in front: a row and a char of the shown text.
    pub fn read_cursor(&self) -> (usize, usize) {
        self.editing.read_cursor()
    }

    /// Read mode has a selection.
    pub fn read_selects(&self) -> bool {
        self.editing.read_selects()
    }

    /// The selection of read mode, start before end, both ends in it.
    pub fn read_selection(&self) -> Option<((usize, usize), (usize, usize))> {
        self.editing.read_selection()
    }

    /// The last row of the read view of the note pane as its blocks render now (DOC-2).
    pub fn read_last_row(&self) -> Option<usize> {
        self.editing.read_last_row()
    }

    /// The place of the read cursor as the last document `path` keeps it, with the place in the
    /// text of the document `open` (DOC-4).
    pub fn read_place(&self, path: String, open: Option<&Path>) -> LastDoc {
        self.editing.read_place(path, open)
    }

    /// The row `row` of the read view of the key `key` as plain text.
    pub fn read_row_text(&self, key: Option<u64>, row: usize) -> Option<&str> {
        self.editing.read_row_text(key, row)
    }

    /// The row of the read view of the key `key` where the source line `line` starts.
    pub fn read_row_of_line(&self, key: Option<u64>, line: usize) -> Option<usize> {
        self.editing.read_row_of_line(key, line)
    }

    /// The row `row` of the read view of the key `key` is a row of an annotation (DOC-19).
    pub fn read_row_is_note(&self, key: Option<u64>, row: usize) -> bool {
        self.editing.read_row_is_note(key, row)
    }

    /// The rows of the head above the text of the read view of the key `key`.
    pub fn read_head_rows(&self, key: Option<u64>) -> usize {
        self.editing.read_head_rows(key)
    }

    /// The selected rows of read mode of the rows of the key `key`; without a selection, the
    /// paragraph under the cursor.
    pub fn read_selection_rows(&self, key: Option<u64>) -> (usize, usize) {
        self.editing.read_selection_rows(key)
    }

    /// The text of the selection of read mode, or of the paragraph under the cursor (DOC-19).
    pub fn read_selection_text(&self, key: Option<u64>) -> String {
        self.editing.read_selection_text(key)
    }

    /// The text of a drag of the mouse in read mode between two cells `(x, y)` of the read view:
    /// each end is the char under its cell, or the end of its row right of its text; `lines`:
    /// whole lines, also in a table (PANES-43, PANES-70). None where the read view keeps no rows,
    /// as for a large document (DOC-27).
    pub fn read_drag_text(&self, key: Option<u64>, cells: Ends, lines: bool) -> Option<String> {
        let ends = self.drag_cells(key, cells)?;
        Some(self.editing.read_drag_text(key, ends, lines))
    }

    /// The places of a drag of the mouse in read mode between two cells `(x, y)` of the read view,
    /// in the order of the drag, from which its release takes its text: a key of read mode right
    /// after the drag selects them and takes the same text (NOTE-18, PANES-70). None as for
    /// `read_drag_text`, and where the drag holds no text, as the release copies none: a key then
    /// acts as with no selection. `lines`: the drag selects whole lines (PANES-43).
    pub fn read_drag_places(&self, key: Option<u64>, cells: Ends, lines: bool) -> Option<Ends> {
        let ends = self.drag_cells(key, cells)?;
        self.editing.read_drag_places(key, ends, lines)
    }

    /// The rows and chars of two cells `(x, y)` of the read view: each the char under its cell, or
    /// the end of its row right of its text; none where the read view keeps no rows (DOC-27).
    fn drag_cells(&self, key: Option<u64>, cells: Ends) -> Option<Ends> {
        if self.large_shows() || self.read_row_text(key, 0).is_none() {
            return None;
        }
        let place = |(x, y): (usize, usize)| {
            let row = self.read_scroll() + y;
            let text = self.read_row_text(key, row).unwrap_or_default();
            let end = text.trim_end().chars().count();
            (row, select::char_at(text, x).unwrap_or(end))
        };
        Some((place(cells.0), place(cells.1)))
    }

    /// The selection of read mode is in a table (PANES-34).
    pub fn read_selects_in_table(&self, key: Option<u64>) -> bool {
        self.editing.read_selects_in_table(key)
    }

    /// The selected rows of read mode as a query of the find panel (FIND-19).
    pub fn read_seed(&self, key: Option<u64>) -> String {
        self.editing.read_seed(key)
    }

    /// The first and the last source line of the rows `a` to `b` of read mode in the lines `src`.
    pub fn read_source_lines(
        &self,
        key: Option<u64>,
        src: &[String],
        rows: (usize, usize),
    ) -> (usize, usize) {
        self.editing.read_source_lines(key, src, rows)
    }

    /// The source lines of the text of the editor in front.
    pub fn edit_lines(&self) -> &[String] {
        self.editing.edit_lines()
    }

    /// The source line `row` of the text of the editor in front.
    pub fn edit_line(&self, row: usize) -> Option<&str> {
        self.editing.edit_line(row)
    }

    /// The text of the editor in front.
    pub fn edit_text(&self) -> String {
        self.editing.edit_text()
    }

    /// The cursor of write mode of the editor in front: a source line and a char.
    pub fn edit_cursor(&self) -> (usize, usize) {
        self.editing.edit_cursor()
    }

    /// The other end of the selection of write mode; the cursor while no text is selected.
    pub fn edit_anchor(&self) -> (usize, usize) {
        self.editing.edit_anchor()
    }

    /// The selection of write mode, start before end, when it is not empty.
    pub fn edit_selection(&self) -> Option<((usize, usize), (usize, usize))> {
        self.editing.edit_selection()
    }

    /// The text of the selection of write mode.
    pub fn edit_selected_text(&self) -> Option<String> {
        self.editing.edit_selected_text()
    }

    /// The column that the cursor of write mode keeps on up and down.
    pub fn edit_want_x(&self) -> Option<usize> {
        self.editing.edit_want_x()
    }

    /// The version of the text of the editor in front: a new edit gives a new one.
    pub fn edit_version(&self) -> u64 {
        self.editing.edit_version()
    }

    /// The document that the note pane holds and the version of its text (DOC-1).
    pub fn held_version(&self) -> Option<(&Path, u64)> {
        self.editing.held_version()
    }

    /// The text of the document that the note pane holds.
    pub fn held_text(&self) -> Option<String> {
        self.editing.held_text()
    }

    /// The time of the last change of the text of the editor in front by a key.
    pub fn last_edit(&self) -> Option<Instant> {
        self.editing.last_edit()
    }

    /// The time since that change at `now`; a text that no key changed is idle since ever.
    pub fn idle(&self, now: Instant) -> Duration {
        self.editing.idle(now)
    }

    /// The text of the editor in front has a change that no save wrote.
    pub fn edit_dirty(&self) -> bool {
        self.editing.edit_dirty()
    }
}

/// What only the unit tests read of the editor in front (COMP-4): a plain answer of the editing
/// group.
#[cfg(test)]
impl Docs {
    /// The room in bytes that the editor in front still wants for the first save of a large
    /// document; none once the room came (BUDGET-1).
    pub(in crate::core::docs) fn spare_wanted(&self) -> Option<usize> {
        self.editing.spare_wanted()
    }
}

#[cfg(test)]
#[path = "editor_queries_tests.rs"]
mod tests;
