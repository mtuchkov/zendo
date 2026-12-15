//! From a key to the input of a panel: the action of the panel, the global action, or the text
//! of a printable key (KEYMAP-1, KEYMAP-2, KEYMAP-4).
use super::super::{Keymap, Pane};
use super::{Act, PaneAct};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// What a key is for the active panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// An action of the panel, or a global action.
    Act(Act),
    /// A printable symbol that goes into the text of a panel that takes text.
    Text(char),
}

/// The char that a key types: a printable key without `ctrl` (KEYMAP-4).
pub fn typed(key: &KeyEvent) -> Option<char> {
    match key.code {
        KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => Some(c),
        _ => None,
    }
}

/// A key that a text could take: no function key, and no `ctrl` or `alt`. In write mode the layer
/// `code` takes only the other keys, so that typing stays (NAV-18).
pub fn may_type(key: &KeyEvent) -> bool {
    !matches!(key.code, KeyCode::F(_))
        && !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
}

/// A key that types a char where text is taken: a printable key without `ctrl` or `alt`
/// (KEYMAP-4).
pub fn types_text(key: &KeyEvent) -> bool {
    matches!(key.code, KeyCode::Char(_))
        && !key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
}

/// The key without its modifiers: a key with a modifier and no action of its own does what the
/// plain key does where text is edited (TEXT-1).
pub fn plain(key: &KeyEvent) -> KeyEvent {
    KeyEvent::new(key.code, KeyModifiers::NONE)
}

impl Keymap {
    /// The action of `key` in the pane of `A`, as a type.
    pub fn get<A: PaneAct>(&self, key: &KeyEvent) -> Option<A> {
        self.local(A::PANE, key).and_then(A::of)
    }

    /// The action of `key` in the pane of `A`; for a key with a modifier and no action, the
    /// action of its plain key that `keep` takes (TEXT-1).
    pub fn get_or_plain<A: PaneAct>(&self, key: &KeyEvent, keep: impl Fn(&A) -> bool) -> Option<A> {
        self.get(key)
            .or_else(|| self.get(&plain(key)).filter(|act| keep(act)))
    }

    /// The action of `key` in `pane` only, as a type.
    pub fn act(&self, pane: Pane, key: &KeyEvent) -> Option<Act> {
        self.local(pane, key).and_then(|name| Act::of(pane, name))
    }

    /// The input of `key` for the panel `pane`; `text`: the panel takes text now. The action of
    /// the panel comes first, then the global action. Where the panel takes text, a printable
    /// symbol without `ctrl` or `alt` is text, also when a global action has it (KEYMAP-4). None:
    /// the key does nothing (KEYMAP-6).
    pub fn resolve(&self, pane: Pane, key: &KeyEvent, text: bool) -> Option<Input> {
        let printable = match key.code {
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                Some(c)
            }
            _ => None,
        };
        if let Some(act) = self.act(pane, key) {
            return Some(Input::Act(act));
        }
        match (printable.filter(|_| text), self.act(Pane::Global, key)) {
            (Some(c), _) => Some(Input::Text(c)),
            (None, Some(act)) => Some(Input::Act(act)),
            (None, None) => None,
        }
    }
}
