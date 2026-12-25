//! The plain data of the reader of a document that the screen and the root name (VIEW-1, DOC-4):
//! the pass of a reader, which editor of the writer it looks at; a position in the rendered rows;
//! and the place of the read cursor in the text of a document. The editors of the docs group
//! decide; no model lives here.
use std::path::PathBuf;

/// A position in the rendered rows: (row, col in chars).
pub type Pos = (usize, usize);

/// Which editor of the writer a reader looks at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pass {
    /// The screen: the note pane is its editor, and a float that is open is not on it.
    Screen,
    /// What is in front: the active editor, the float while one is open (ACTIVE-2).
    #[default]
    Front,
}

/// The place of the cursor and of the other end of the selection in the text of a document: a
/// source line and a char (DOC-4), as the rows with the key `key` show them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextPlace {
    pub doc: PathBuf,
    pub key: u64,
    pub cursor: Pos,
    pub anchor: Option<Pos>,
    /// The cursor, and the other end of the selection, are on a row of the head, which has no
    /// place in the text: they keep their rows.
    pub in_head: (bool, bool),
    /// The chars of decoration before the text where the cursor and the other end stand (a
    /// bullet, a quote bar, the indent of a wrapped item).
    pub lead: (usize, usize),
}

impl TextPlace {
    /// A place with no text of its lines and no decoration.
    pub fn at(doc: PathBuf, key: u64, cursor: Pos) -> Self {
        TextPlace {
            doc,
            key,
            cursor,
            anchor: None,
            in_head: (false, false),
            lead: (0, 0),
        }
    }
}
