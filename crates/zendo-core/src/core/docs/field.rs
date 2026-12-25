//! The one-line fields of the docs group as a message (TEXT-1, TEXT-3): the query of the find
//! panel, the name filter of the tree, and the name or the folder of a question about a file. The
//! group gives each to the child that types in it.

use crate::core::docs::{find, library};
use crate::keys::KeyEvent;

/// The one-line fields of the docs group.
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

/// A key or a paste in the field of the question about a file, as a message of the library.
pub(super) fn field_of_library(msg: FieldMsg) -> library::Msg {
    match msg {
        FieldMsg::Key { act, key } => library::Msg::FieldKey { act, key },
        FieldMsg::Paste(text) => library::Msg::FieldPaste(text),
    }
}

/// A key or a paste in the query of the find panel, as its message.
pub(super) fn field_of_find(msg: FieldMsg) -> find::Msg {
    match msg {
        FieldMsg::Key { act, key } => find::Msg::Key { act, key },
        FieldMsg::Paste(text) => find::Msg::Paste(text),
    }
}

#[cfg(test)]
#[path = "field_tests.rs"]
mod tests;
