//! The keys that the user presses, as plain values of zendo (ADR 0049, step K1): the runtime
//! converts each key event of the terminal into a `KeyEvent` where it reads the terminal, and the
//! keymap, the core and their tests know only these types. They keep the names and the values of
//! the key events of crossterm, so that a key means the same before and after the conversion, but
//! not the state of the keypad and of the lock keys, which nothing in zendo reads.
use super::modifiers::KeyModifiers;
use std::hash::{Hash, Hasher};

/// A key of the keyboard.
#[derive(Debug, PartialOrd, PartialEq, Eq, Clone, Copy, Hash)]
pub enum KeyCode {
    Backspace,
    Enter,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Tab,
    /// Shift and tab, as most terminals send it.
    BackTab,
    Delete,
    Insert,
    /// A function key: `F(1)` is f1.
    F(u8),
    Char(char),
    /// No key: a key event that only carries a meaning, as an action of a test.
    Null,
    Esc,
    CapsLock,
    ScrollLock,
    NumLock,
    PrintScreen,
    Pause,
    Menu,
    /// The middle key of the keypad, 5 without num lock.
    KeypadBegin,
    Media(MediaKeyCode),
    /// A modifier key alone, which only some terminals send.
    Modifier(ModifierKeyCode),
}

/// A media key (`KeyCode::Media`).
#[derive(Debug, PartialOrd, PartialEq, Eq, Clone, Copy, Hash)]
pub enum MediaKeyCode {
    Play,
    Pause,
    PlayPause,
    Reverse,
    Stop,
    FastForward,
    Rewind,
    TrackNext,
    TrackPrevious,
    Record,
    LowerVolume,
    RaiseVolume,
    MuteVolume,
}

/// A modifier key (`KeyCode::Modifier`).
#[derive(Debug, PartialOrd, PartialEq, Eq, Clone, Copy, Hash)]
pub enum ModifierKeyCode {
    LeftShift,
    LeftControl,
    LeftAlt,
    LeftSuper,
    LeftHyper,
    LeftMeta,
    RightShift,
    RightControl,
    RightAlt,
    RightSuper,
    RightHyper,
    RightMeta,
    IsoLevel3Shift,
    IsoLevel5Shift,
}

/// Whether a key goes down, repeats or goes up. A terminal without the kitty keyboard protocol
/// sends only `Press`.
#[derive(Debug, PartialOrd, PartialEq, Eq, Clone, Copy, Hash)]
pub enum KeyEventKind {
    Press,
    Repeat,
    Release,
}

/// A key with its modifiers, as the user presses it.
#[derive(Debug, PartialOrd, Clone, Copy)]
pub struct KeyEvent {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
    pub kind: KeyEventKind,
}

impl KeyEvent {
    /// A key that goes down.
    pub const fn new(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new_with_kind(code, modifiers, KeyEventKind::Press)
    }

    pub const fn new_with_kind(
        code: KeyCode,
        modifiers: KeyModifiers,
        kind: KeyEventKind,
    ) -> KeyEvent {
        KeyEvent {
            code,
            modifiers,
            kind,
        }
    }

    /// The key with Shift if and only if its character is an upper case letter: `J` and shift-j
    /// are one key.
    fn normalize_case(mut self) -> KeyEvent {
        let KeyCode::Char(c) = self.code else {
            return self;
        };
        if c.is_ascii_uppercase() {
            self.modifiers.insert(KeyModifiers::SHIFT);
        } else if self.modifiers.contains(KeyModifiers::SHIFT) {
            self.code = KeyCode::Char(c.to_ascii_uppercase());
        }
        self
    }
}

impl From<KeyCode> for KeyEvent {
    fn from(code: KeyCode) -> Self {
        KeyEvent::new(code, KeyModifiers::NONE)
    }
}

/// Two keys are one key after `normalize_case`.
impl PartialEq for KeyEvent {
    fn eq(&self, other: &KeyEvent) -> bool {
        let (a, b) = (self.normalize_case(), other.normalize_case());
        (a.code, a.modifiers, a.kind) == (b.code, b.modifiers, b.kind)
    }
}

impl Eq for KeyEvent {}

impl Hash for KeyEvent {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let key = self.normalize_case();
        (key.code, key.modifiers, key.kind).hash(state);
    }
}

#[cfg(test)]
#[path = "event_tests.rs"]
mod tests;
