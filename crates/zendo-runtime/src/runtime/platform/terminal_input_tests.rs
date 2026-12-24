use super::{code, key, modifiers, mouse};
use crate::keys::event::{KeyCode, KeyEvent, KeyEventKind};
use crate::keys::modifiers::KeyModifiers;
use crate::keys::mouse::{MouseButton, MouseEvent, MouseEventKind};
use ratatui::crossterm::event as term;

// ADR 0049, step K1: a key of the terminal becomes the key of zendo with the same code, the same
// modifiers and the same kind.
#[test]
fn a_key_of_the_terminal_keeps_its_code_its_modifiers_and_its_kind() {
    let ctrl_shift = term::KeyModifiers::CONTROL | term::KeyModifiers::SHIFT;
    let up = term::KeyEvent::new_with_kind(
        term::KeyCode::Char('B'),
        ctrl_shift,
        term::KeyEventKind::Release,
    );
    assert_eq!(
        key(up),
        KeyEvent::new_with_kind(
            KeyCode::Char('B'),
            KeyModifiers::CONTROL | KeyModifiers::SHIFT,
            KeyEventKind::Release
        )
    );
    let f5 = key(term::KeyEvent::new(
        term::KeyCode::F(5),
        term::KeyModifiers::NONE,
    ));
    assert_eq!(f5, KeyEvent::from(KeyCode::F(5)));
    assert_eq!(f5.kind, KeyEventKind::Press);
}

// ADR 0049, step K1: each code and each set of modifiers reads the same on both sides, so that a
// key that zendo writes by its name (`Key::spec`) keeps that name.
#[test]
fn each_code_and_each_modifier_reads_the_same_on_both_sides() {
    let codes = [
        term::KeyCode::Backspace,
        term::KeyCode::BackTab,
        term::KeyCode::Insert,
        term::KeyCode::F(12),
        term::KeyCode::Char('é'),
        term::KeyCode::Null,
        term::KeyCode::KeypadBegin,
        term::KeyCode::PrintScreen,
        term::KeyCode::Media(term::MediaKeyCode::PlayPause),
        term::KeyCode::Modifier(term::ModifierKeyCode::IsoLevel5Shift),
    ];
    for c in codes {
        assert_eq!(format!("{:?}", code(c)), format!("{c:?}"));
    }
    for bits in 0..=u8::MAX {
        let m = term::KeyModifiers::from_bits_truncate(bits);
        assert_eq!(
            format!("{:?}", modifiers(m)),
            format!("{m:?}"),
            "bits {bits:#x}"
        );
    }
}

// ADR 0049, step K1; MOUSE-1: a mouse event of the terminal keeps its kind, its button, its cell
// and its modifiers.
#[test]
fn a_mouse_event_of_the_terminal_keeps_its_place() {
    let drag = term::MouseEvent {
        kind: term::MouseEventKind::Drag(term::MouseButton::Middle),
        column: 7,
        row: 3,
        modifiers: term::KeyModifiers::ALT,
    };
    assert_eq!(
        mouse(drag),
        MouseEvent {
            kind: MouseEventKind::Drag(MouseButton::Middle),
            column: 7,
            row: 3,
            modifiers: KeyModifiers::ALT,
        }
    );
    let scroll = term::MouseEvent {
        kind: term::MouseEventKind::ScrollLeft,
        modifiers: term::KeyModifiers::NONE,
        ..drag
    };
    assert_eq!(mouse(scroll).kind, MouseEventKind::ScrollLeft);
}

// ADR 0049, step K1: the seam drops the state of the keypad and of the lock keys on purpose, as
// nothing reads it: the Enter of the keypad with Caps Lock on is the Enter of the main keyboard.
#[test]
fn the_state_of_the_keypad_and_the_lock_keys_is_dropped() {
    let mut keypad = term::KeyEvent::new(term::KeyCode::Enter, term::KeyModifiers::NONE);
    keypad.state = term::KeyEventState::KEYPAD | term::KeyEventState::CAPS_LOCK;
    let main = term::KeyEvent::new(term::KeyCode::Enter, term::KeyModifiers::NONE);
    assert_ne!(keypad, main, "crossterm tells the two apart by their state");
    assert_eq!(key(keypad), key(main));
    assert_eq!(key(keypad), KeyEvent::from(KeyCode::Enter));
}
