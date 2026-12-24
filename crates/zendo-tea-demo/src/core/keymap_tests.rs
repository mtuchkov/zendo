use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::{Action, Binding, Chord, Keymap, Panel};

fn binding(c: char, mods: KeyModifiers, action: Action, label: &str) -> Binding {
    Binding {
        chord: Chord {
            code: KeyCode::Char(c),
            mods,
        },
        action,
        label: label.to_owned(),
    }
}

fn keymap() -> Keymap {
    Keymap {
        global: vec![binding('c', KeyModifiers::CONTROL, Action::Quit, "ctrl-c")],
        panels: vec![
            (
                Panel::Board,
                binding('q', KeyModifiers::NONE, Action::Quit, "q"),
            ),
            (
                Panel::Conflict,
                binding('q', KeyModifiers::NONE, Action::KeepMine, "q"),
            ),
        ],
    }
}

#[test]
fn the_panel_comes_before_the_global_keymap() {
    // KEYMAP-2, KEYMAP-3, KEYMAP-6: the same key has the action of the active panel; a global key
    // works in each panel; a key with no action gives nothing.
    let keys = keymap();
    let press = |c, mods| KeyEvent::new(KeyCode::Char(c), mods);
    assert_eq!(
        keys.action(Panel::Board, &press('q', KeyModifiers::NONE)),
        Some(Action::Quit)
    );
    assert_eq!(
        keys.action(Panel::Conflict, &press('q', KeyModifiers::NONE)),
        Some(Action::KeepMine)
    );
    assert_eq!(
        keys.action(Panel::Notice, &press('q', KeyModifiers::NONE)),
        None
    );
    assert!(
        [Panel::Board, Panel::Conflict, Panel::Notice]
            .iter()
            .all(|p| keys.action(*p, &press('c', KeyModifiers::CONTROL)) == Some(Action::Quit))
    );
}

#[test]
fn a_hint_names_the_key_of_the_keymap() {
    // KEYMAP-5: the name of a key on the screen is data of the keymap, the key of the panel first.
    let keys = keymap();
    assert_eq!(keys.hint(Panel::Board, Action::Quit), Some("q"));
    assert_eq!(keys.hint(Panel::Notice, Action::Quit), Some("ctrl-c"));
    assert_eq!(keys.hint(Panel::Board, Action::NewSeed), None);
}
