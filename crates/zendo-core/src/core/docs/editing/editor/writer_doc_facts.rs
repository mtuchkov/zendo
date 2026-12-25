//! What the parent asks of the editor in front about its reader, its editor and the document of
//! its read view, to give it on as a fact of the group (COMP-2, PILLAR-4): plain answers, so that
//! no code outside the pillar names the writer, its reader or its draft.
use super::Writer;
use crate::core::docs::editing::editor::{Geometry, Mode};
use crate::core::shared::read_place::Pass;
use crate::core::shared::read_place::Pos;
use crate::text::markdown::Kept;
use ratatui::layout::Rect;
use std::path::Path;
use std::rc::Rc;

impl Writer {
    /// The other end of the selection of the read cursor in front.
    pub fn read_anchor(&self) -> Option<Pos> {
        self.reader().anchor()
    }

    /// The screen row of the read cursor in front at the last draw.
    pub fn read_cursor_y(&self) -> usize {
        self.reader().cursor_y()
    }

    /// The columns of the table of the selection in the rows of the key `key`, when the selection
    /// starts in a cell of a table with box borders (PANES-34): none outside a table, and `None`
    /// columns in a table with no column under the selection.
    pub fn read_table_cols(&self, key: Option<u64>) -> Option<Option<(usize, usize)>> {
        self.reader().table_cols(&self.read_rows(key).text)
    }

    /// The text of the selection of the read cursor in front in the rows `text`, with no row of an
    /// annotation; without a selection, of the paragraph under the cursor.
    pub fn read_selection_in(&self, text: &[String]) -> String {
        let note: &[bool] = &[];
        self.reader().selection_text(text, note)
    }

    /// The other end of the selection of write mode in front, while one is set.
    pub fn edit_anchor_at(&self) -> Option<Pos> {
        self.editor().anchor
    }

    /// The next undo of the editor in front undoes a change from outside (UNDO-12).
    pub fn edit_external_next(&self) -> bool {
        self.editor().external_next()
    }

    /// The selection of write mode in front, as the editor has it.
    pub fn edit_selection_at(&self) -> Option<(Pos, Pos)> {
        self.editor().selection()
    }

    /// The place of the float on the screen, while one is open (FLOAT-2).
    pub fn float_rect(&self) -> Option<Rect> {
        self.float().map(|float| float.rect)
    }

    /// The blocks of the document of the read view of the note pane, while it has one.
    pub fn document_kept(&self) -> Option<&Kept> {
        self.document().map(|d| d.kept())
    }

    /// The file of the document of the read view of the note pane, while it has one.
    pub fn document_path(&self) -> Option<&Path> {
        self.document().map(|d| d.path())
    }

    /// The lines of the head of the document of the read view, while it has one.
    pub fn document_head(&self) -> Option<&[String]> {
        self.document().map(|d| d.head())
    }

    /// The rows of the head of the document of the read view, while it has one.
    pub fn document_head_rows(&self) -> Option<usize> {
        self.document().map(|d| d.head_rows())
    }

    /// The renders of the document of the read view, while it has one.
    pub fn document_renders(&self) -> Option<usize> {
        self.document().map(|d| d.renders())
    }

    /// The rows of the document of the read view, while it has one.
    pub fn document_rows(&self) -> Option<Rc<Geometry>> {
        self.document().map(|d| Rc::clone(d.geometry()))
    }

    /// The blocks of the document of write mode of the pass `pass`: the float in front, else the
    /// note pane (DOC-7).
    pub fn written_kept_in(&self, pass: Pass) -> Option<&Kept> {
        self.seen(pass).written_document().map(|d| d.kept())
    }

    /// The mode of the editor of the pass `pass` (ACTIVE-2).
    pub fn mode_in(&self, pass: Pass) -> Mode {
        self.seen(pass).mode()
    }

    /// The scroll and the read cursor of the editor of the pass `pass`.
    pub fn read_place_in(&self, pass: Pass) -> (usize, Pos) {
        let reader = self.seen(pass).reader();
        (reader.scroll(), reader.cursor())
    }

    /// The other end of the selection of the read cursor of the pass `pass`.
    pub fn read_anchor_in(&self, pass: Pass) -> Option<Pos> {
        self.seen(pass).reader().anchor()
    }
}
