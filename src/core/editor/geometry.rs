//! The geometry of the read view of a document (DOC-2): its rows after the wrap, as plain text,
//! the row of each source line and the words of each row; no style of the theme (DOC-3). The
//! model keeps it, and `update` moves the cursor and selects in it, with no frame drawn.

/// The rows of the read view of a document at one width.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Geometry {
    /// What the rows are of: the text, the head, the kind of the file and the width.
    pub key: u64,
    /// The rows as plain text.
    pub text: Vec<String>,
    /// The row of each source line.
    pub rows: Vec<usize>,
    /// The words of prose of each row.
    pub words: Vec<usize>,
}
