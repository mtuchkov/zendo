//! The one-line fields of the library as a message (TEXT-1, TEXT-3): the query of the find panel,
//! the name filter of the tree, and the name or the folder of a question about a file.
use super::Files;
use crate::text::field::Typed;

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
    Key { act: Option<&'static str>, key: ratatui::crossterm::event::KeyEvent },
    /// A paste from the terminal.
    Paste(String),
}

/// A key or a paste in the field `at`.
#[derive(Clone, Debug)]
pub struct Msg {
    pub at: FieldAt,
    pub what: FieldMsg,
}

/// The update of the one-line fields, a part of the library.
pub fn update(files: &mut Files, msg: Msg) -> Option<Typed> {
    files.field_update(msg)
}

impl Files {
    /// The field takes the key or the paste; none: the field is not open.
    fn field_update(&mut self, msg: Msg) -> Option<Typed> {
        let field = match msg.at {
            FieldAt::Find => return self.find.update(crate::core::app::FindMsg::Field(msg.what)).into_iter().find_map(|out| if let crate::core::app::FindOut::Typed(typed) = out { Some(typed) } else { None }),
            FieldAt::Filter => self.filter_field(),
            FieldAt::Prompt => self.prompt.as_mut()?.field_mut(),
        };
        field.map(|f| type_in(f, msg.what))
    }
}

/// The field takes a key or a paste.
pub(crate) fn type_in(field: &mut crate::text::field::Field, what: FieldMsg) -> Typed {
    match what {
        FieldMsg::Key { act, key } => field.key(act, &key),
        FieldMsg::Paste(text) => {
            field.paste(&text);
            Typed::Changed
        }
    }
}
