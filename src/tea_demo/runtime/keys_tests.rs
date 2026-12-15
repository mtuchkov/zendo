use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::keymap;
use crate::tea_demo::core::keymap::{Action, Panel};

#[test]
fn the_default_keys() {
    // TEA-16: `ctrl-c` quits everywhere; `q` and `n` on the field; `k` and `t` in the conflict.
    let keys = keymap();
    let plain = |c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
    let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(
        [Panel::Board, Panel::Conflict, Panel::Notice]
            .iter()
            .all(|panel| keys.action(*panel, &ctrl_c) == Some(Action::Quit))
    );
    assert_eq!(keys.action(Panel::Board, &plain('q')), Some(Action::Quit));
    assert_eq!(
        keys.action(Panel::Board, &plain('n')),
        Some(Action::NewSeed)
    );
    assert_eq!(
        keys.action(Panel::Conflict, &plain('k')),
        Some(Action::KeepMine)
    );
    assert_eq!(
        keys.action(Panel::Conflict, &plain('t')),
        Some(Action::TakeDisk)
    );
    assert_eq!(keys.action(Panel::Conflict, &plain('n')), None);
}

#[test]
fn each_key_has_its_name_for_the_hints() {
    // KEYMAP-5: the core shows the names that come with the keymap.
    let keys = keymap();
    assert_eq!(keys.hint(Panel::Board, Action::NewSeed), Some("n"));
    assert_eq!(keys.hint(Panel::Conflict, Action::KeepMine), Some("k"));
    assert_eq!(keys.hint(Panel::Conflict, Action::Quit), Some("ctrl-c"));
}
