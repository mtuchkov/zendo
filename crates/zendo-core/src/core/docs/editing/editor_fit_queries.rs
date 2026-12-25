//! What the root asks of the docs group, which asks the editing group, for the fit of the screen (COMP-2, DOC-4, DOC-10, DOC-25,
//! D22-1, D22-2, #290): plain answers about the documents of the editor, and the messages of the
//! read view that the editor decides. The root makes the keys of the rows and sends the messages;
//! the editor answers each from its own model.
use super::editor::Pass;
use super::{Editing, Msg};
use std::path::Path;

/// A row of the rows of a document and its place in the text (DOC-25).
type RowPlace = (usize, (usize, isize));

/// The read cursor on its row of the view, and the places in the text of the cursor and of the
/// other end of the selection (D22-2).
type ReadPlaces = (usize, (usize, isize), Option<(usize, isize)>);

impl Editing {
    /// The key of the document of the read view: what its rows are of.
    pub(in crate::core::docs) fn read_document_key(&self) -> Option<u64> {
        self.writer.read_document_key()
    }

    /// Whether the blocks of the rows `from..to` of the body of the document of the key `key` are
    /// current; none while the document is of another key (DOC-25).
    pub(in crate::core::docs) fn read_rows_current(
        &self,
        key: u64,
        rows: (usize, usize),
    ) -> Option<bool> {
        self.writer.read_rows_current(key, rows)
    }

    /// The document of the read view is the file `path`, under the key `key` or with the stamp
    /// `stamp` of its text (D22-3, BUDGET-1).
    pub(in crate::core::docs) fn read_same_text(&self, key: u64, stamp: u64, path: &Path) -> bool {
        self.writer.read_same_text(key, stamp, path)
    }

    /// The live block of the document of write mode of the pass, while it is of the key `key`
    /// (DOC-7, MODEL-7).
    pub(in crate::core::docs) fn written_live_in(
        &self,
        pass: Pass,
        key: u64,
    ) -> Option<Option<(usize, bool)>> {
        self.writer.written_live_in(pass, key)
    }

    /// Whether the blocks of the rows `from..to` of the document of write mode of the pass, of the
    /// key `key`, are current (DOC-25).
    pub(in crate::core::docs) fn written_current_in(
        &self,
        pass: Pass,
        key: u64,
        rows: (usize, usize),
    ) -> Option<bool> {
        self.writer.written_current_in(pass, key, rows)
    }

    /// The row of the document of write mode of the pass that the screen keeps through a render,
    /// and its place in the text (D22-1).
    pub(in crate::core::docs) fn written_anchor_in(
        &self,
        pass: Pass,
        head: usize,
        view: (usize, usize),
    ) -> Option<RowPlace> {
        self.writer.written_anchor_in(pass, head, view)
    }

    /// After a render of write mode of the pass, the correction of the view that keeps the text of
    /// the row `top` on the screen (D22-1).
    pub(in crate::core::docs) fn written_moved_in(
        &self,
        pass: Pass,
        top: Option<RowPlace>,
    ) -> Option<Msg> {
        self.writer.written_moved_in(pass, top).map(Msg::Reader)
    }

    /// The messages of the read view of the pass that put the cursor and the selection back on
    /// their places in the text of the document `doc`, with the source lines `src` (DOC-4).
    pub(in crate::core::docs) fn text_place_in(
        &self,
        pass: Pass,
        doc: &Path,
        src: &[String],
    ) -> Vec<Msg> {
        let msgs = self.writer.text_place_in(pass, doc, src);
        msgs.into_iter().map(Msg::Reader).collect()
    }

    /// The places of the read cursor of the pass and of the other end of the selection on rows of
    /// current blocks, under `head` rows of the head (D22-2).
    pub(in crate::core::docs) fn read_places_in(
        &self,
        pass: Pass,
        head: usize,
    ) -> Option<ReadPlaces> {
        self.writer.read_places_in(pass, head)
    }

    /// After a render of other blocks, the messages of the read view of the pass that move the
    /// cursor and the other end to the new rows of their places (DOC-4, D22-2).
    pub(in crate::core::docs) fn read_places_moved_in(
        &self,
        pass: Pass,
        places: ReadPlaces,
        head: usize,
    ) -> Vec<Msg> {
        let msgs = self.writer.read_places_moved_in(pass, places, head);
        msgs.into_iter().map(Msg::Reader).collect()
    }
}
