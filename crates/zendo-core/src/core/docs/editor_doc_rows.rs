//! The blocks and the rows of the documents of the editor in front, which only the tests read: the
//! graph counts each of them as a read of a type below the group (`Kept`, `Geometry`), so they
//! stay test-only, a trade that the plan records for the review of the user.
use super::Docs;
use crate::core::docs::editing::Geometry;
use crate::core::shared::read_place::Pass;
use crate::text::markdown::Kept;
use std::rc::Rc;

impl Docs {
    /// The rows of the read view of the key `key`, while the model has them; else no rows.
    pub fn read_rows(&self, key: Option<u64>) -> Rc<Geometry> {
        self.editing.read_rows(key)
    }

    /// The blocks of the document of the read view of the note pane, while it has one.
    pub fn document_kept(&self) -> Option<&Kept> {
        self.editing.document_kept()
    }

    /// The rows of the document of the read view, while it has one.
    pub fn document_rows(&self) -> Option<Rc<Geometry>> {
        self.editing.document_rows()
    }

    /// The blocks of the document of write mode of the pass `pass`: the float in front, else
    /// the note pane (DOC-7).
    pub fn written_kept_in(&self, pass: Pass) -> Option<&Kept> {
        self.editing.written_kept_in(pass)
    }
}
