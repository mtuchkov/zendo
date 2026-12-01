//! The docs group, the parent of the components of the documents (COMP-1, COMP-8, COMP-10): the
//! library of the documents with the file tree and the find panel, the editors of the note pane and
//! the float, the writes that wait for the runtime, the undo history of the documents, and the
//! delta with the visit that counts. They send each other out-messages, so they have one parent
//! below the root.
use crate::app::{Files, Work, Writer};

/// The models of the docs group.
#[derive(Default)]
pub struct Docs {
    /// The documents and the open one, the file tree, the find panel, the questions about a file.
    pub files: Files,
    /// The note pane and the float: the draft in the editor and its view (the read cursor, the
    /// selection, the scroll), the float, the mark of "say it here".
    pub writer: Writer,
    /// The writes of documents that the runtime has not confirmed (WRITE-13).
    pub(crate) writes: crate::app::Writes,
    /// The loglets of the documents, in `.zendo/db.log.json` (UNDO-4).
    pub logs: crate::setup::logs::Logs,
    /// The delta and the visit that counts.
    pub work: Work,
}
