//! The typed actions and the way of a key to the input of a panel.
use super::super::{ACTIONS, KeyConfig, Keymap, Pane};
use super::Input;
use crate::keys::act::Act;
use crate::keys::act::GlobalAct;
use crate::keys::act::WriteAct;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn key(code: KeyCode, mods: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, mods)
}

#[test]
fn the_types_name_each_action_of_the_keymap() {
    // KEYMAP-1, KEYMAP-5: each action of the keymap files is a variant of the enum of its pane,
    // with the same name, and no variant is without an action.
    let typed: Vec<(Pane, &str)> = Act::all().map(|act| (act.pane(), act.name())).collect();
    let listed: Vec<(Pane, &str)> = ACTIONS
        .iter()
        .map(|action| (action.pane, action.name))
        .collect();
    assert_eq!(typed, listed);
    assert!(Act::all().all(|act| Act::of(act.pane(), act.name()) == Some(act)));
}

#[test]
fn a_changed_key_changes_no_component() {
    // KEYMAP-1: the default keymap with `ctrl-b` for `bold` in write mode, and a keymap with
    // `alt-w` for it: the editor gets the same action both times.
    let defaults = Keymap::defaults();
    let cfg: KeyConfig = toml::from_str("[write]\nbold = \"alt-w\"\n").unwrap();
    let (changed, problems) = Keymap::new(None, &cfg);
    assert!(problems.is_empty(), "{problems:?}");
    let bold = Some(Input::Act(Act::Write(WriteAct::Bold)));
    assert_eq!(
        defaults.resolve(
            Pane::Write,
            &key(KeyCode::Char('b'), KeyModifiers::CONTROL),
            true
        ),
        bold
    );
    assert_eq!(
        changed.resolve(
            Pane::Write,
            &key(KeyCode::Char('w'), KeyModifiers::ALT),
            true
        ),
        bold
    );
}

#[test]
fn a_printable_global_key_needs_ctrl_or_alt_where_text_goes() {
    // KEYMAP-4, KEYMAP-6: the global action `help` on `?` and on `alt-?`. In the file tree `?` is
    // the action; in write mode `?` is text and `alt-?` is the action. A key with no action and
    // no text does nothing.
    let cfg: KeyConfig = toml::from_str("[global]\nhelp = [\"?\", \"alt-?\"]\n").unwrap();
    let (keys, problems) = Keymap::new(None, &cfg);
    assert!(problems.is_empty(), "{problems:?}");
    let help = Some(Input::Act(Act::Global(GlobalAct::Help)));
    assert_eq!(
        keys.resolve(
            Pane::Tree,
            &key(KeyCode::Char('?'), KeyModifiers::NONE),
            false
        ),
        help
    );
    assert_eq!(
        keys.resolve(
            Pane::Write,
            &key(KeyCode::Char('?'), KeyModifiers::NONE),
            true
        ),
        Some(Input::Text('?'))
    );
    assert_eq!(
        keys.resolve(
            Pane::Write,
            &key(KeyCode::Char('?'), KeyModifiers::ALT),
            true
        ),
        help
    );
    assert_eq!(
        keys.resolve(Pane::Tree, &key(KeyCode::F(12), KeyModifiers::NONE), false),
        None
    );
}
