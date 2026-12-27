//! The one-line fields of the navigation group as the messages of its children (TEXT-1, TEXT-3):
//! the query of the find panel and the name or the folder of a question about a file. The group
//! gives each to the child that types in it.

use super::{find, library};
use crate::core::shared::field_msg::FieldMsg;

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
