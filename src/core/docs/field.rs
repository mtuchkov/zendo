//! The one-line fields of the docs group as a message (TEXT-1, TEXT-3): the query of the find
//! panel, the name filter of the tree, and the name or the folder of a question about a file. The
//! group gives each to the child that types in it.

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
        key: ratatui::crossterm::event::KeyEvent,
    },
    /// A paste from the terminal.
    Paste(String),
}

/// A key or a paste in the field of the question about a file, as a message of the library.
pub(super) fn field_of_library(msg: FieldMsg) -> crate::core::library::Msg {
    match msg {
        FieldMsg::Key { act, key } => crate::core::library::Msg::FieldKey { act, key },
        FieldMsg::Paste(text) => crate::core::library::Msg::FieldPaste(text),
    }
}
