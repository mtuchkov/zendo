//! What the tests and the root read of the editor in front and of the document of its read view:
//! plain answers, so that no code outside the pillar names the writer, its reader or its draft
//! (COMP-2, PILLAR-4, step S6). Each answer is the one of the editor in front.
use super::Docs;
use crate::core::docs::editor::{Geometry, Mode, Say};
use crate::core::shared::Ticket;
use crate::core::shared::read_place::{Pass, Pos};
use crate::text::markdown::Kept;
use ratatui::layout::Rect;
use std::path::Path;
use std::rc::Rc;

impl Docs {
    /// The mode of the editor in front: write mode in the float, else the mode of the note pane
    /// (ACTIVE-2).
    pub fn mode(&self) -> Mode {
        self.writer.mode()
    }

    /// The renders of the blocks of the document of the read view (DOC-7, MODEL-7).
    pub fn renders(&self) -> usize {
        self.writer.renders()
    }

    /// The renders of the live blocks of write mode, of the note pane and of the float (MODEL-7).
    pub fn live_renders(&self) -> usize {
        self.writer.live_renders()
    }

    /// The geometries that the document of the read view made so far (DOC-7).
    pub fn geometries(&self) -> usize {
        self.writer.geometries()
    }

    /// The mark of "say it here" while one shows (NOTE-25).
    pub fn say_mark(&self) -> Option<&Say> {
        self.writer.say()
    }

    /// The place of the float on the screen, while one is open (FLOAT-2).
    pub fn float_rect(&self) -> Option<Rect> {
        self.writer.float_rect()
    }

    /// The other end of the selection of the read cursor in front.
    pub fn read_anchor(&self) -> Option<Pos> {
        self.writer.read_anchor()
    }

    /// The screen row of the read cursor in front at the last draw.
    pub fn read_cursor_y(&self) -> usize {
        self.writer.read_cursor_y()
    }

    /// The ask of annotations that waits, with its ticket and the version of its text (DOC-20).
    pub fn annotations_asked(&self) -> Option<(Ticket, u64)> {
        self.writer.annotations_asked()
    }

    /// The rows of the read view of the key `key`, while the model has them; else no rows.
    pub fn read_rows(&self, key: Option<u64>) -> Rc<Geometry> {
        self.writer.read_rows(key)
    }

    /// The columns of the table of the selection in the rows of the key `key`, when the selection
    /// starts in a cell of a table with box borders (PANES-34).
    pub fn read_table_cols(&self, key: Option<u64>) -> Option<Option<(usize, usize)>> {
        self.writer.read_table_cols(key)
    }

    /// The text of the selection of the read cursor in front in the rows `text`, with no row of an
    /// annotation; without a selection, of the paragraph under the cursor.
    pub fn read_selection_in(&self, text: &[String]) -> String {
        self.writer.read_selection_in(text)
    }

    /// The file of the editor in front, while it has one.
    pub fn edit_file(&self) -> Option<&Path> {
        self.writer.file()
    }

    /// The other end of the selection of write mode in front, while one is set.
    pub fn edit_anchor_at(&self) -> Option<Pos> {
        self.writer.edit_anchor_at()
    }

    /// The next undo of the editor in front undoes a change from outside (UNDO-12).
    pub fn edit_external_next(&self) -> bool {
        self.writer.edit_external_next()
    }

    /// The selection of write mode in front, as the editor has it.
    pub fn edit_selection_at(&self) -> Option<(Pos, Pos)> {
        self.writer.edit_selection_at()
    }

    /// The blocks of the document of the read view of the note pane, while it has one.
    pub fn document_kept(&self) -> Option<&Kept> {
        self.writer.document_kept()
    }

    /// The file of the document of the read view of the note pane, while it has one.
    pub fn document_path(&self) -> Option<&Path> {
        self.writer.document_path()
    }

    /// The lines of the head of the document of the read view, while it has one.
    pub fn document_head(&self) -> Option<&[String]> {
        self.writer.document_head()
    }

    /// The rows of the head of the document of the read view, while it has one.
    pub fn document_head_rows(&self) -> Option<usize> {
        self.writer.document_head_rows()
    }

    /// The renders of the document of the read view, while it has one.
    pub fn document_renders(&self) -> Option<usize> {
        self.writer.document_renders()
    }

    /// The rows of the document of the read view, while it has one.
    pub fn document_rows(&self) -> Option<Rc<Geometry>> {
        self.writer.document_rows()
    }

    /// The blocks of the document of write mode of the pass `pass`: the float in front, else the
    /// note pane (DOC-7).
    pub fn written_kept_in(&self, pass: Pass) -> Option<&Kept> {
        self.writer.written_kept_in(pass)
    }

    /// The mode of the editor of the pass `pass` (ACTIVE-2).
    pub fn mode_in(&self, pass: Pass) -> Mode {
        self.writer.mode_in(pass)
    }

    /// The number of the float among the floats that the writer opened, while one is open (VIEW-6).
    pub fn float_number(&self) -> Option<u64> {
        self.writer.float_number()
    }

    /// The other end of the selection of the read cursor of the pass `pass`.
    pub fn read_anchor_in(&self, pass: Pass) -> Option<Pos> {
        self.writer.read_anchor_in(pass)
    }

    /// The read cursor and the scroll of the editor of the pass `pass`.
    pub fn read_place_in(&self, pass: Pass) -> (usize, Pos) {
        self.writer.read_place_in(pass)
    }
}
