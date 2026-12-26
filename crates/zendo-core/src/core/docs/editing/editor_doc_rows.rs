//! The blocks and the rows of the documents of the editor in front, which only the tests read
//! through the facts of the docs group of the same names.
use super::Editing;
use crate::core::docs::editing::editor::Geometry;
use crate::core::shared::read_place::Pass;
use crate::text::markdown::Kept;
use std::rc::Rc;

impl Editing {
    /// The rows of the read view of the key `key`, while the model has them; else no rows.
    pub(in crate::core::docs) fn read_rows(&self, key: Option<u64>) -> Rc<Geometry> {
        self.writer.read_rows(key)
    }

    /// The blocks of the document of the read view of the note pane, while it has one.
    pub(in crate::core::docs) fn document_kept(&self) -> Option<&Kept> {
        self.writer.document_kept()
    }

    /// The rows of the document of the read view, while it has one.
    pub(in crate::core::docs) fn document_rows(&self) -> Option<Rc<Geometry>> {
        self.writer.document_rows()
    }

    /// The blocks of the document of write mode of the pass `pass`: the float in front, else
    /// the note pane (DOC-7).
    pub(in crate::core::docs) fn written_kept_in(&self, pass: Pass) -> Option<&Kept> {
        self.writer.written_kept_in(pass)
    }
}
