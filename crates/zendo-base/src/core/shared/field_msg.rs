//! The one-line fields of the documents as a message (TEXT-1, TEXT-3): the query of the find
//! panel, the name filter of the tree, and the name or the folder of a question about a file. The
//! root sends a key or a paste to the field that has the focus; the navigation group gives it to
//! the child that types in it. No model lives here.
use crate::keys::KeyEvent;

/// The one-line fields of the documents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldAt {
    /// The query of the find panel.
    Find,
    /// The name filter of the tree.
    Filter,
    /// The name or the folder of a question about a file.
    Prompt,
}

/// What goes into a one-line field.
#[derive(Clone, Debug)]
pub enum FieldMsg {
    /// A key, with its action of `[textbox]`, or none for typing.
    Key {
        act: Option<&'static str>,
        key: KeyEvent,
    },
    /// A paste from the terminal.
    Paste(String),
}
