//! What the parent asks of the editor in front to decide (COMP-2, VIEW-1): plain answers about the
//! mode, the float, the mark of "say it here", the read cursor and the text of write mode. The
//! answers name no type of the model: the parent decides from them, and changes the editor only by
//! its messages. Each answer that has a form for one pass is that form for the pass in front, so
//! that one code path answers (`writer_pass_facts.rs`).
#[cfg(test)]
use super::Pass;
use super::Writer;
use crate::core::shared::state::LastDoc;
#[cfg(test)]
use chrono::{DateTime, Local};
use std::path::Path;

impl Writer {
    /// The editor in front is in write mode: the float, or the note pane in write mode (ACTIVE-2).
    #[cfg(test)]
    pub fn writing(&self) -> bool {
        self.writes_in(Pass::Front)
    }

    /// A float with a new note is open (FLOAT-1).
    #[cfg(test)]
    pub fn float_open(&self) -> bool {
        self.float_in(Pass::Front)
    }

    /// The open float shows the error that turned the notes off, in place of the note (PROFILE-16).
    pub fn float_failed(&self) -> bool {
        self.float.as_ref().is_some_and(|f| f.error.is_some())
    }

    /// When the user opened the float that is open: the float of a title is the float of that time
    /// (FLOAT-7, FLOAT-19).
    #[cfg(test)]
    pub fn float_opened(&self) -> Option<DateTime<Local>> {
        self.float_opened_in(Pass::Front)
    }

    /// The thread that answers at the mark of "say it here", while the mark is on.
    pub fn say_key(&self) -> Option<&str> {
        self.say.as_ref().map(|say| say.key.as_str())
    }

    /// The first row of the screen of the editor in front.
    #[cfg(test)]
    pub fn read_scroll(&self) -> usize {
        self.read_scroll_in(Pass::Front)
    }

    /// The read cursor of the editor in front: a row and a char of the shown text.
    pub fn read_cursor(&self) -> (usize, usize) {
        self.reader().cursor()
    }

    /// Read mode has a selection: the read cursor has another end.
    #[cfg(test)]
    pub fn read_selects(&self) -> bool {
        self.read_selects_in(Pass::Front)
    }

    /// The selection of read mode, start before end, both ends in it.
    pub fn read_selection(&self) -> Option<((usize, usize), (usize, usize))> {
        self.reader().selection()
    }

    /// The last row of the read view of the note pane as its blocks render now: the head rows and
    /// the rows of the text; none before the model has the rows (DOC-2).
    pub fn read_last_row(&self) -> Option<usize> {
        self.document()
            .map(|d| (d.head_rows() + d.kept().totals().0).saturating_sub(1))
    }

    /// The place of the read cursor as the last document `path` keeps it: the scroll, the row and
    /// the char on the screen, and the place in the text when the last rows of the document `open`
    /// made it and the cursor is in the text, not in the head (DOC-4).
    pub fn read_place(&self, path: String, open: Option<&Path>) -> LastDoc {
        let reader = self.reader();
        let text = reader
            .at()
            .filter(|at| Some(at.doc.as_path()) == open && !at.in_head.0)
            .map(|at| at.cursor);
        LastDoc {
            path,
            scroll: reader.scroll(),
            row: reader.row(),
            col: reader.col(),
            text,
            ..LastDoc::default()
        }
    }

    /// The source lines of the text of the editor in front.
    #[cfg(test)]
    pub fn edit_lines(&self) -> &[String] {
        self.lines_in(Pass::Front)
    }

    /// The source line `row` of the text of the editor in front.
    pub fn edit_line(&self, row: usize) -> Option<&str> {
        self.editor().lines.get(row).map(String::as_str)
    }

    /// The text of the editor in front.
    #[cfg(test)]
    pub fn edit_text(&self) -> String {
        self.text_in(Pass::Front)
    }

    /// The cursor of write mode of the editor in front: a source line and a char.
    #[cfg(test)]
    pub fn edit_cursor(&self) -> (usize, usize) {
        self.cursor_in(Pass::Front)
    }

    /// The other end of the selection of write mode; the cursor while no text is selected.
    pub fn edit_anchor(&self) -> (usize, usize) {
        let e = self.editor();
        e.anchor.unwrap_or((e.row, e.col))
    }

    /// The selection of write mode, start before end, when it is not empty.
    #[cfg(test)]
    pub fn edit_selection(&self) -> Option<((usize, usize), (usize, usize))> {
        self.selection_in(Pass::Front)
    }

    /// The text of the selection of write mode.
    pub fn edit_selected_text(&self) -> Option<String> {
        self.editor().selected_text()
    }

    /// The column that the cursor of write mode keeps on up and down.
    pub fn edit_want_x(&self) -> Option<usize> {
        self.editor().want_x
    }

    /// The version of the text of the editor in front: a new edit gives a new one.
    #[cfg(test)]
    pub fn edit_version(&self) -> u64 {
        self.version_in(Pass::Front)
    }

    /// The document that the note pane holds and the version of its text (DOC-1).
    pub fn held_version(&self) -> Option<(&Path, u64)> {
        self.held().map(|(path, e)| (path, e.version()))
    }

    /// The source lines and the version of the text that the note pane holds, while it holds the
    /// file `path` (DOC-1).
    pub fn held_lines(&self, path: &Path) -> Option<(&[String], u64)> {
        self.held()
            .filter(|(held, _)| *held == path)
            .map(|(_, e)| (e.lines.as_slice(), e.version()))
    }

    /// The tags of the text of the note pane from the blocks of the document of read mode, while
    /// they are of the file `path` at the version `version` of the held text: a key scans only the
    /// lines that it changed (BUDGET-1).
    pub fn held_tags(&self, path: &Path, version: u64) -> Option<Vec<String>> {
        self.document()
            .filter(|d| d.version() == Some(version) && d.path() == path)
            .map(|d| d.kept().tags().to_vec())
    }

    /// The text of the document that the note pane holds.
    pub fn held_text(&self) -> Option<String> {
        self.held().map(|(_, e)| e.text())
    }

    /// The text of the editor in front has a change that no save wrote.
    #[cfg(test)]
    pub fn edit_dirty(&self) -> bool {
        self.save_in(Pass::Front).dirty
    }

    /// The next undo of the editor in front takes back a change of another writer (UNDO-12).
    pub fn undoes_external(&self) -> bool {
        self.editor().external_next()
    }
}

#[cfg(test)]
#[path = "writer_facts_tests.rs"]
mod tests;
