//! A one-line text field with a cursor and a selection: find, search, the tree filter, a file
//! name. Every field has the same keys, from `[textbox]` of the keymap (TEXT-1, TEXT-2, TEXT-11).
use super::editor::{Editor, char_width};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::ops::Deref;

/// A one-line text: the editor with one line.
#[derive(Clone, Debug)]
pub struct Field {
    e: Editor,
}

/// What a key did in a field. The view of the field does the clipboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Typed {
    /// The text changed.
    Changed,
    /// Only the cursor or the selection moved.
    Moved,
    /// Copy this text.
    Copy(String),
    /// The text changed; copy what went out.
    Cut(String),
    /// Paste the clipboard with `paste`.
    Paste,
    /// No key of the field: the view of the field does it.
    Not,
}

impl Default for Field {
    fn default() -> Self {
        Self { e: Editor::new("") }
    }
}

impl PartialEq for Field {
    fn eq(&self, other: &Self) -> bool {
        self.text() == other.text() && self.cursor() == other.cursor()
    }
}

impl Eq for Field {}

/// A field reads as its text: `field.trim()`, `field.starts_with('?')`.
impl Deref for Field {
    type Target = str;
    fn deref(&self) -> &str {
        self.text()
    }
}

impl From<&str> for Field {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl From<String> for Field {
    fn from(text: String) -> Self {
        Self::new(&text)
    }
}

impl Field {
    /// A field with this text and the cursor at its end.
    pub fn new(text: &str) -> Self {
        let mut f = Self::default();
        f.set(text);
        f
    }

    pub fn text(&self) -> &str {
        &self.e.lines[0]
    }

    pub fn is_empty(&self) -> bool {
        self.text().is_empty()
    }

    /// The new text, the cursor at its end.
    pub fn set(&mut self, text: &str) {
        self.e = Editor::new(&one_line(text));
        self.e.end();
    }

    /// The new text `text` from outside the typing, as one change that `undo` takes back before
    /// the typing; the cursor at the char `at`, at most the end, with no selection (UNDO-1).
    pub fn replace_at(&mut self, text: &str, at: usize) {
        // The typing before, the new text and the keys after it are three changes: neither joins
        // the next (UNDO-7). The text goes in as it is, a tab too.
        self.e.commit();
        self.e.end_group();
        self.e.set_text(&one_line(text));
        self.e.commit();
        self.e.end_group();
        (self.e.anchor, self.e.col, self.e.want_x) =
            (None, at.min(self.text().chars().count()), None);
    }

    pub fn clear(&mut self) {
        self.set("");
    }

    /// The cursor: the char index in the text.
    pub fn cursor(&self) -> usize {
        self.e.col
    }

    /// The columns on the screen before the cursor.
    pub fn cursor_width(&self) -> usize {
        self.text()
            .chars()
            .take(self.cursor())
            .map(char_width)
            .sum()
    }

    /// The selection as a char range, start before end.
    pub fn selection(&self) -> Option<(usize, usize)> {
        self.e.selection().map(|((_, a), (_, b))| (a, b))
    }

    /// Put the text in at the cursor, in place of the selection; a new line becomes a space
    /// (TEXT-3). The text changed.
    pub fn paste(&mut self, text: &str) -> Typed {
        self.e.type_str(&one_line(text));
        self.e.commit();
        Typed::Changed
    }

    /// A key: `act` is its action in `[textbox]` of the keymap, when it has one.
    /// The field keeps its changes in a loglet in memory: `undo` and `redo` (UNDO-1, UNDO-5).
    pub fn key(&mut self, act: Option<&str>, k: &KeyEvent) -> Typed {
        let typed = match act.map(|a| self.action(a)) {
            Some(Typed::Not) | None => self.plain(k),
            Some(t) => t,
        };
        self.e.commit();
        typed
    }

    fn action(&mut self, a: &str) -> Typed {
        let sel = self.e.selected_text();
        match a {
            "copy" => sel.map_or(Typed::Moved, Typed::Copy),
            "cut" => sel.map_or(Typed::Moved, |t| {
                self.e.delete_selection();
                Typed::Cut(t)
            }),
            "paste" => Typed::Paste,
            "delete_word" => self.changed(|e| e.delete_selection_or(Editor::delete_word_back)),
            "clear" => self.changed(Editor::clear_text),
            "undo" => changed_if(self.e.undo()),
            "redo" => changed_if(self.e.redo()),
            _ if self.e.line_move(a) => Typed::Moved,
            _ => Typed::Not,
        }
    }

    /// A key that is no action: typing, deleting and the arrows.
    fn plain(&mut self, k: &KeyEvent) -> Typed {
        let typed = !k
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT);
        let name = match k.code {
            KeyCode::Char(c) if typed => return self.changed(|e| e.type_char(c)),
            KeyCode::Backspace => {
                return self.changed(|e| e.delete_selection_or(Editor::backspace));
            }
            KeyCode::Delete => return self.changed(|e| e.delete_selection_or(Editor::delete)),
            KeyCode::Left => "left",
            KeyCode::Right => "right",
            KeyCode::Home => "home",
            KeyCode::End => "end",
            _ => return Typed::Not,
        };
        self.e.line_move(name);
        Typed::Moved
    }

    fn changed(&mut self, f: impl FnOnce(&mut Editor)) -> Typed {
        f(&mut self.e);
        Typed::Changed
    }
}

/// `Changed` when the text changed, else `Moved`.
fn changed_if(changed: bool) -> Typed {
    if changed {
        Typed::Changed
    } else {
        Typed::Moved
    }
}

/// The text in one line: the new lines at the end go, the others become spaces.
fn one_line(text: &str) -> String {
    text.trim_end_matches(['\n', '\r'])
        .replace("\r\n", " ")
        .replace(['\n', '\r'], " ")
}

#[cfg(test)]
#[path = "field_tests.rs"]
mod tests;
