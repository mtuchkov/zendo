//! The keys of the demo as data (KEYMAP-5, TEA-16). The core gets them, with the name of each
//! key for the hints, and holds no key itself.

use ratatui::crossterm::event::{KeyCode, KeyModifiers};

use crate::tea_demo::core::keymap::{Action, Binding, Chord, Keymap, Panel};

pub fn keymap() -> Keymap {
    let bind = |c: char, mods: KeyModifiers, label: &str, action: Action| Binding {
        chord: Chord {
            code: KeyCode::Char(c),
            mods,
        },
        action,
        label: label.to_owned(),
    };
    let plain = |c: char, action: Action| bind(c, KeyModifiers::NONE, &c.to_string(), action);
    Keymap {
        global: vec![bind('c', KeyModifiers::CONTROL, "ctrl-c", Action::Quit)],
        panels: vec![
            (Panel::Board, plain('q', Action::Quit)),
            (Panel::Board, plain('n', Action::NewSeed)),
            (Panel::Conflict, plain('k', Action::KeepMine)),
            (Panel::Conflict, plain('t', Action::TakeDisk)),
            (Panel::Notice, plain('q', Action::Quit)),
        ],
    }
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
