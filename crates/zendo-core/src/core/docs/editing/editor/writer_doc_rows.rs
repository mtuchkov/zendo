//! The blocks and the rows of the documents of the editor in front, which only the tests read
//! through the facts of the editing group of the same names.
use super::Writer;
use crate::core::docs::editing::editor::Geometry;
use crate::core::shared::read_place::Pass;
use crate::text::markdown::Kept;
use std::rc::Rc;

impl Writer {
    /// The blocks of the document of the read view of the note pane, while it has one.
    pub fn document_kept(&self) -> Option<&Kept> {
        self.document().map(|d| d.kept())
    }

    /// The rows of the document of the read view, while it has one.
    pub fn document_rows(&self) -> Option<Rc<Geometry>> {
        self.document().map(|d| Rc::clone(d.geometry()))
    }

    /// The blocks of the document of write mode of the pass `pass`: the float in front, else
    /// the note pane (DOC-7).
    pub fn written_kept_in(&self, pass: Pass) -> Option<&Kept> {
        self.seen(pass).written_document().map(|d| d.kept())
    }
}
