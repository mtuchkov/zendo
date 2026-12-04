//! The annotations of the document of the note pane (DOC-19 to DOC-24): the writer gives the ask
//! and the answer to the document, and the read view holds to the text when the rows move.
use super::Writer;
use crate::core::editor::{Annotated, Moved};

impl Writer {
    /// The core asks for the annotations of the document of the note pane, with the places
    /// `reserve` of the structure reserved at once (DOC-20).
    pub(in crate::core::editor) fn ask_annotations(&mut self, reserve: &[(usize, usize)]) {
        let Some(moved) = self.document.as_mut().map(|d| d.ask_annotations(reserve)) else { return };
        self.annotations_moved(&moved);
    }

    /// The answer of a source of annotations, which the document applies only with the ticket of
    /// the latest ask and the version of the text now (DOC-24).
    pub(in crate::core::editor) fn annotated(&mut self, answer: Annotated) {
        let Some(moved) = self.document.as_mut().and_then(|d| d.annotated(answer)) else { return };
        self.annotations_moved(&moved);
    }

    /// New annotations moved the rows: the scroll holds to the text of the top row of the screen,
    /// and the cursor and the other end of the selection to their text (DOC-21); their places in
    /// the text are the places on the new rows.
    fn annotations_moved(&mut self, moved: &Moved) {
        let Some(head) = self.document.as_ref().map(super::super::Document::head_rows) else { return };
        let row = |r: usize| if r < head { r } else { head + moved.row(r - head) };
        let v = &mut self.view;
        let (scroll, cursor, anchor) = (row(v.scroll()), row(v.row()), v.anchor().map(|a| row(a.0)));
        v.rows_moved(scroll, cursor, anchor);
        if let Some((from, to)) = moved.keys {
            v.rekey(from, to);
        }
    }
}
