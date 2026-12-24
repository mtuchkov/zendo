use super::super::modifiers::KeyModifiers;
use super::{KeyCode, KeyEvent, KeyEventKind};
use std::collections::HashSet;

// ADR 0049, step K1; KEYMAP-1: a key of zendo is the same key with and without Shift where its
// character says it: `J` and shift-j are one key, as they are one key in the keymap.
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
