//! The name or the folder of a question about a file, a one-line field that the library types in
//! (TEXT-1, TEXT-3).
use super::{Library, Out};

impl Library {
    /// The field of the question takes a key, with its action of `[textbox]` or none for typing;
    /// none: no question with a field is open.
    pub(super) fn field_key(
        &mut self,
        act: Option<&'static str>,
        key: &ratatui::crossterm::event::KeyEvent,
    ) -> Option<Out> {
        let field = self.prompt.as_mut()?.field_mut()?;
        Some(Out::Typed(field.key(act, key)))
    }

    /// The field of the question takes a paste; none: no question with a field is open.
    pub(super) fn field_paste(&mut self, text: &str) -> Option<Out> {
        let field = self.prompt.as_mut()?.field_mut()?;
        Some(Out::Typed(field.paste(text)))
    }
}
