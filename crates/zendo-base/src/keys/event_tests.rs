use super::super::{Key, KeyModifiers};
use super::{KeyCode, KeyEvent, KeyEventKind};
use std::collections::HashSet;

// ADR 0049, step K1: a key event of zendo is the same event with and without Shift where its
// character says it: `J` and shift-j are one event, as they are for crossterm.
#[test]
fn an_upper_case_letter_and_shift_are_one_key() {
    let (none, shift) = (KeyModifiers::NONE, KeyModifiers::SHIFT);
    let upper = KeyEvent::new(KeyCode::Char('J'), none);
    let shifted = KeyEvent::new(KeyCode::Char('j'), shift);
    assert_eq!(upper, shifted);
    assert_eq!(upper, KeyEvent::new(KeyCode::Char('J'), shift));
    assert_ne!(upper, KeyEvent::new(KeyCode::Char('j'), none));
    let set: HashSet<KeyEvent> = [upper, shifted].into_iter().collect();
    assert_eq!(set.len(), 1, "one key hashes as one: {set:?}");
}

// ADR 0049, step K1: a key goes down by default, and the kind tells a key that goes up apart.
#[test]
fn a_key_goes_down_unless_it_says_so() {
    let down = KeyEvent::from(KeyCode::Enter);
    assert_eq!(down.kind, KeyEventKind::Press);
    assert_eq!(down, KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    let up = KeyEvent::new_with_kind(KeyCode::Enter, KeyModifiers::NONE, KeyEventKind::Release);
    assert_eq!(up.kind, KeyEventKind::Release);
    assert_ne!(down, up);
}

// ADR 0049, step K1: the modifiers are a set; its Debug text names them as crossterm does.
#[test]
fn the_modifiers_are_a_set() {
    let mut m = KeyModifiers::CONTROL | KeyModifiers::SHIFT;
    assert!(m.contains(KeyModifiers::CONTROL) && m.intersects(KeyModifiers::ALT | m));
    assert!(!m.contains(KeyModifiers::CONTROL | KeyModifiers::ALT));
    assert_eq!(m - KeyModifiers::SHIFT, KeyModifiers::CONTROL);
    assert_eq!(m & KeyModifiers::SHIFT, KeyModifiers::SHIFT);
    assert_eq!(format!("{m:?}"), "KeyModifiers(SHIFT | CONTROL)");
    m.remove(KeyModifiers::CONTROL | KeyModifiers::SHIFT);
    assert!(m.is_empty() && m == KeyModifiers::empty());
    assert_eq!(format!("{m:?}"), "KeyModifiers(0x0)");
    m |= KeyModifiers::ALT;
    m.insert(KeyModifiers::META);
    assert_eq!(m.bits(), 0b0010_0100);
    assert_eq!(
        KeyModifiers::from_bits_truncate(0b1111_1111).bits(),
        0b0011_1111
    );
}

// ADR 0049, step K1; KEYMAP-5: the keymap file names the keys as before: each name of the config
// gives a key that writes the same name back.
#[test]
fn the_names_of_the_keymap_file_stay() {
    let names = [
        "enter",
        "esc",
        "tab",
        "space",
        "backspace",
        "delete",
        "up",
        "down",
        "left",
        "right",
        "home",
        "end",
        "pageup",
        "pagedown",
        "f1",
        "f12",
        "ctrl-b",
        "alt-}",
        "ctrl-shift-b",
        "J",
        "shift-down",
        "+",
    ];
    for name in names {
        let key = Key::parse(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(key.spec(), name, "the name of {key:?}");
    }
    let insert = Key::from_event(&KeyEvent::from(KeyCode::Insert));
    assert_eq!(
        insert.spec(),
        "insert",
        "a key with no name of its own writes its Debug name"
    );
}
