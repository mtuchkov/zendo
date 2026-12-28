//! What the root asks of the docs group, which asks the editing group, about the editor in front,
//! to decide: plain answers, so that the root reads no type of the editor and no reader of it
//! (COMP-2, VIEW-1, #290). The editor answers each from its own model; the decisions are messages
//! of the editor. Each answer that has a form for one pass is that form for the pass in front
//! (`editor_pass_queries.rs`).
use super::Editing;
use super::editor::Pass;
use crate::core::shared::state::LastDoc;
use chrono::{DateTime, Local};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

impl Editing {
    /// The editor in front is in write mode (ACTIVE-2).
    pub(in crate::core::docs) fn writing(&self) -> bool {
        self.writes_in(Pass::Front)
    }

    /// A float with a new note is open (FLOAT-1).
    pub(in crate::core::docs) fn float_open(&self) -> bool {
        self.float_in(Pass::Front)
    }

    /// The open float shows the error that turned the notes off (PROFILE-16).
    pub(in crate::core::docs) fn float_failed(&self) -> bool {
        self.writer.float_failed()
    }

    /// The file of the text of the editor in front; none before the first save of a new note.
    pub(in crate::core::docs) fn edit_path(&self) -> Option<&PathBuf> {
        self.path_in(Pass::Front)
    }

    /// The question before the undo of an external change is open (UNDO-12).
    pub(in crate::core::docs) fn asks_external(&self) -> bool {
        self.writer.asks_external()
    }

    /// When the user opened the float that is open (FLOAT-7, FLOAT-19).
    pub(in crate::core::docs) fn float_opened(&self) -> Option<DateTime<Local>> {
        self.float_opened_in(Pass::Front)
    }

    /// The thread that answers at the mark of "say it here", while the mark is on.
    pub(in crate::core::docs) fn say_key(&self) -> Option<&str> {
        self.writer.say_key()
    }

    /// The first row of the screen of the editor in front.
    pub(in crate::core::docs) fn read_scroll(&self) -> usize {
        self.read_scroll_in(Pass::Front)
    }

    /// The read cursor of the editor in front: a row and a char of the shown text.
    pub(in crate::core::docs) fn read_cursor(&self) -> (usize, usize) {
        self.writer.read_cursor()
    }

    /// Read mode has a selection.
    pub(in crate::core::docs) fn read_selects(&self) -> bool {
        self.read_selects_in(Pass::Front)
    }

    /// The selection of read mode, start before end, both ends in it.
    pub(in crate::core::docs) fn read_selection(&self) -> Option<((usize, usize), (usize, usize))> {
        self.writer.read_selection()
    }

    /// The last row of the read view of the note pane as its blocks render now (DOC-2).
    pub(in crate::core::docs) fn read_last_row(&self) -> Option<usize> {
        self.writer.read_last_row()
    }

    /// The place of the read cursor as the last document `path` keeps it, with the place in the
    /// text of the document `open` (DOC-4).
    pub(in crate::core::docs) fn read_place(&self, path: String, open: Option<&Path>) -> LastDoc {
        self.writer.read_place(path, open)
    }

    /// The row `row` of the read view of the key `key` as plain text.
    pub(in crate::core::docs) fn read_row_text(
        &self,
        key: Option<u64>,
        row: usize,
    ) -> Option<&str> {
        self.writer.read_row_text(key, row)
    }

    /// The row of the read view of the key `key` where the source line `line` starts.
    pub(in crate::core::docs) fn read_row_of_line(
        &self,
        key: Option<u64>,
        line: usize,
    ) -> Option<usize> {
        self.writer.read_row_of_line(key, line)
    }

    /// The row `row` of the read view of the key `key` is a row of an annotation (DOC-19).
    pub(in crate::core::docs) fn read_row_is_note(&self, key: Option<u64>, row: usize) -> bool {
        self.writer.read_row_is_note(key, row)
    }

    /// The rows of the head above the text of the read view of the key `key`.
    pub(in crate::core::docs) fn read_head_rows(&self, key: Option<u64>) -> usize {
        self.writer.read_head_rows(key)
    }

    /// The selected rows of read mode of the rows of the key `key`; without a selection, the
    /// paragraph under the cursor.
    pub(in crate::core::docs) fn read_selection_rows(&self, key: Option<u64>) -> (usize, usize) {
        self.writer.read_selection_rows(key)
    }

    /// The text of the selection of read mode, or of the paragraph under the cursor (DOC-19).
    pub(in crate::core::docs) fn read_selection_text(&self, key: Option<u64>) -> String {
        self.writer.read_selection_text(key)
    }

    /// The text of a drag of the mouse in read mode (PANES-43, PANES-70).
    pub(in crate::core::docs) fn read_drag_text(
        &self,
        key: Option<u64>,
        ends: ((usize, usize), (usize, usize)),
        lines: bool,
    ) -> String {
        self.writer.read_drag_text(key, ends, lines)
    }

    /// The places of a drag of the mouse in read mode, in the order of the drag (PANES-70,
    /// NOTE-18).
    pub(in crate::core::docs) fn read_drag_places(
        &self,
        key: Option<u64>,
        ends: ((usize, usize), (usize, usize)),
        lines: bool,
    ) -> Option<((usize, usize), (usize, usize))> {
        self.writer.read_drag_places(key, ends, lines)
    }

    /// The selection of read mode is in a table (PANES-34).
    pub(in crate::core::docs) fn read_selects_in_table(&self, key: Option<u64>) -> bool {
        self.writer.read_selects_in_table(key)
    }

    /// The selected rows of read mode as a query of the find panel (FIND-19).
    pub(in crate::core::docs) fn read_seed(&self, key: Option<u64>) -> String {
        self.writer.read_seed(key)
    }

    /// The first and the last source line of the rows `a` to `b` of read mode in the lines `src`.
    pub(in crate::core::docs) fn read_source_lines(
        &self,
        key: Option<u64>,
        src: &[String],
        rows: (usize, usize),
    ) -> (usize, usize) {
        self.writer.read_source_lines(key, src, rows)
    }

    /// The source lines of the text of the editor in front.
    pub(in crate::core::docs) fn edit_lines(&self) -> &[String] {
        self.lines_in(Pass::Front)
    }

    /// The source line `row` of the text of the editor in front.
    pub(in crate::core::docs) fn edit_line(&self, row: usize) -> Option<&str> {
        self.writer.edit_line(row)
    }

    /// The text of the editor in front.
    pub(in crate::core::docs) fn edit_text(&self) -> String {
        self.text_in(Pass::Front)
    }

    /// The cursor of write mode of the editor in front: a source line and a char.
    pub(in crate::core::docs) fn edit_cursor(&self) -> (usize, usize) {
        self.cursor_in(Pass::Front)
    }

    /// The other end of the selection of write mode; the cursor while no text is selected.
    pub(in crate::core::docs) fn edit_anchor(&self) -> (usize, usize) {
        self.writer.edit_anchor()
    }

    /// The selection of write mode, start before end, when it is not empty.
    pub(in crate::core::docs) fn edit_selection(&self) -> Option<((usize, usize), (usize, usize))> {
        self.selection_in(Pass::Front)
    }

    /// The text of the selection of write mode.
    pub(in crate::core::docs) fn edit_selected_text(&self) -> Option<String> {
        self.writer.edit_selected_text()
    }

    /// The column that the cursor of write mode keeps on up and down.
    pub(in crate::core::docs) fn edit_want_x(&self) -> Option<usize> {
        self.writer.edit_want_x()
    }

    /// The version of the text of the editor in front: a new edit gives a new one.
    pub(in crate::core::docs) fn edit_version(&self) -> u64 {
        self.version_in(Pass::Front)
    }

    /// The document that the note pane holds and the version of its text (DOC-1).
    pub(in crate::core::docs) fn held_version(&self) -> Option<(&Path, u64)> {
        self.writer.held_version()
    }

    /// The text of the document that the note pane holds.
    pub(in crate::core::docs) fn held_text(&self) -> Option<String> {
        self.writer.held_text()
    }

    /// The time of the last change of the text of the editor in front by a key.
    pub(in crate::core::docs) fn last_edit(&self) -> Option<Instant> {
        self.last_edit_in(Pass::Front)
    }

    /// The time since that change at `now`; a text that no key changed is idle since ever.
    pub(in crate::core::docs) fn idle(&self, now: Instant) -> Duration {
        self.writer.idle(now)
    }

    /// The text of the editor in front has a change that no save wrote.
    pub(in crate::core::docs) fn edit_dirty(&self) -> bool {
        self.save_in(Pass::Front).dirty
    }

    /// The documents that the editors hold: the one of the float, and the one of the note pane.
    pub(in crate::core::docs) fn written_docs(&self) -> Vec<PathBuf> {
        self.writer.written_docs()
    }

    /// The text of the last save and the text of the first editor that writes the document
    /// `path`: what a change from outside meets (WRITE-18).
    pub(in crate::core::docs) fn unsaved_of(&self, path: &Path) -> Option<(String, String)> {
        self.writer.unsaved_of(path)
    }
}

/// What only the unit tests of the docs group read of the editor in front (COMP-4).
#[cfg(test)]
impl Editing {
    /// The room in bytes that the editor in front still wants for the first save of a large
    /// document; none once the room came (BUDGET-1).
    pub(in crate::core::docs) fn spare_wanted(&self) -> Option<usize> {
        self.writer.editor().spare_wanted()
    }
}
