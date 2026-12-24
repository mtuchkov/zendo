//! A key becomes an action through the keymap, and an action becomes a message of the active
//! panel (chapter 9 of the zendo book). The keymap is data: the core holds no key, and no name of
//! a key (KEYMAP-5).

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Quit,
    NewSeed,
    KeepMine,
    TakeDisk,
}

/// The panel that gets the keys (ACTIVE-1). The demo has no modes, so a panel has one keymap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    Board,
    Conflict,
    /// The only layer while the screen is too small (TEA-6).
    Notice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    pub code: KeyCode,
    pub mods: KeyModifiers,
}

impl From<&KeyEvent> for Chord {
    fn from(key: &KeyEvent) -> Self {
        Self {
            code: key.code,
            mods: key.modifiers,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binding {
    pub chord: Chord,
    pub action: Action,
    /// The key as a hint on the screen names it.
    pub label: String,
}

#[derive(Clone, Debug, Default)]
pub struct Keymap {
    pub global: Vec<Binding>,
    pub panels: Vec<(Panel, Binding)>,
}

impl Keymap {
    /// The keymap of `panel` first, then the global keymap (KEYMAP-2, KEYMAP-6).
    pub fn action(&self, panel: Panel, key: &KeyEvent) -> Option<Action> {
        let chord = Chord::from(key);
        self.bindings(panel)
            .find(|binding| binding.chord == chord)
            .map(|binding| binding.action)
    }

    /// The name of the key that does `action` in `panel`, for a hint; `None` when no key does.
    pub fn hint(&self, panel: Panel, action: Action) -> Option<&str> {
        self.bindings(panel)
            .find(|binding| binding.action == action)
            .map(|binding| binding.label.as_str())
    }

    fn bindings(&self, panel: Panel) -> impl Iterator<Item = &Binding> {
        let local = self
            .panels
            .iter()
            .filter(move |(p, _)| *p == panel)
            .map(|(_, binding)| binding);
        local.chain(&self.global)
    }
}

#[cfg(test)]
#[path = "keymap_tests.rs"]
mod tests;
