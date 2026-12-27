//! The input of the terminal: its thread, and the seam of the keys (ADR 0049, step K1), the one
//! place where a key or a mouse event of crossterm becomes a key or a mouse event of zendo, as the
//! runtime reads the terminal. The core, the keymap and base know only the types of zendo.
use crate::keys::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MediaKeyCode, ModifierKeyCode, MouseButton,
    MouseEvent, MouseEventKind,
};
use ratatui::crossterm::event::{self as term, Event};
use std::thread;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// An input event and the time when the input thread read it: the time of its actions starts
/// there, so the wait in the queue is in it (RESP-1).
pub struct Input {
    pub event: Event,
    pub read: Instant,
}

/// Terminal input runs on its own thread.
pub fn spawn_input(tx: mpsc::UnboundedSender<Input>) {
    thread::spawn(move || {
        loop {
            match term::poll(Duration::from_millis(100)) {
                Ok(true) => match term::read() {
                    Ok(event) => {
                        if tx
                            .send(Input {
                                event,
                                read: Instant::now(),
                            })
                            .is_err()
                        {
                            return;
                        }
                    }
                    Err(_) => return,
                },
                Ok(false) => {}
                Err(_) => return,
            }
        }
    });
}

/// The key of zendo of the key event `k` of the terminal. The state of the keypad and of the lock
/// keys (`KeyEventState`) is dropped on purpose: nothing in zendo reads it, and the keymap tells
/// the keys apart by their code and their modifiers, so the Enter of the keypad is Enter.
pub fn key(k: term::KeyEvent) -> KeyEvent {
    let kind = match k.kind {
        term::KeyEventKind::Press => KeyEventKind::Press,
        term::KeyEventKind::Repeat => KeyEventKind::Repeat,
        term::KeyEventKind::Release => KeyEventKind::Release,
    };
    KeyEvent::new_with_kind(code(k.code), modifiers(k.modifiers), kind)
}

/// The mouse event of zendo of the mouse event `m` of the terminal.
pub fn mouse(m: term::MouseEvent) -> MouseEvent {
    let button = |b: term::MouseButton| match b {
        term::MouseButton::Left => MouseButton::Left,
        term::MouseButton::Right => MouseButton::Right,
        term::MouseButton::Middle => MouseButton::Middle,
    };
    let kind = match m.kind {
        term::MouseEventKind::Down(b) => MouseEventKind::Down(button(b)),
        term::MouseEventKind::Up(b) => MouseEventKind::Up(button(b)),
        term::MouseEventKind::Drag(b) => MouseEventKind::Drag(button(b)),
        term::MouseEventKind::Moved => MouseEventKind::Moved,
        term::MouseEventKind::ScrollDown => MouseEventKind::ScrollDown,
        term::MouseEventKind::ScrollUp => MouseEventKind::ScrollUp,
        term::MouseEventKind::ScrollLeft => MouseEventKind::ScrollLeft,
        term::MouseEventKind::ScrollRight => MouseEventKind::ScrollRight,
    };
    MouseEvent {
        kind,
        column: m.column,
        row: m.row,
        modifiers: modifiers(m.modifiers),
    }
}

/// The modifiers have the same bits on both sides.
fn modifiers(m: term::KeyModifiers) -> KeyModifiers {
    KeyModifiers::from_bits_truncate(m.bits())
}

/// The key code of zendo of the key code `c` of the terminal.
fn code(c: term::KeyCode) -> KeyCode {
    match c {
        term::KeyCode::Backspace => KeyCode::Backspace,
        term::KeyCode::Enter => KeyCode::Enter,
        term::KeyCode::Left => KeyCode::Left,
        term::KeyCode::Right => KeyCode::Right,
        term::KeyCode::Up => KeyCode::Up,
        term::KeyCode::Down => KeyCode::Down,
        term::KeyCode::Home => KeyCode::Home,
        term::KeyCode::End => KeyCode::End,
        term::KeyCode::PageUp => KeyCode::PageUp,
        term::KeyCode::PageDown => KeyCode::PageDown,
        term::KeyCode::Tab => KeyCode::Tab,
        term::KeyCode::BackTab => KeyCode::BackTab,
        term::KeyCode::Delete => KeyCode::Delete,
        term::KeyCode::Insert => KeyCode::Insert,
        term::KeyCode::F(n) => KeyCode::F(n),
        term::KeyCode::Char(c) => KeyCode::Char(c),
        term::KeyCode::Null => KeyCode::Null,
        term::KeyCode::Esc => KeyCode::Esc,
        term::KeyCode::CapsLock => KeyCode::CapsLock,
        term::KeyCode::ScrollLock => KeyCode::ScrollLock,
        term::KeyCode::NumLock => KeyCode::NumLock,
        term::KeyCode::PrintScreen => KeyCode::PrintScreen,
        term::KeyCode::Pause => KeyCode::Pause,
        term::KeyCode::Menu => KeyCode::Menu,
        term::KeyCode::KeypadBegin => KeyCode::KeypadBegin,
        term::KeyCode::Media(m) => KeyCode::Media(media(m)),
        term::KeyCode::Modifier(m) => KeyCode::Modifier(modifier_key(m)),
    }
}

fn media(m: term::MediaKeyCode) -> MediaKeyCode {
    match m {
        term::MediaKeyCode::Play => MediaKeyCode::Play,
        term::MediaKeyCode::Pause => MediaKeyCode::Pause,
        term::MediaKeyCode::PlayPause => MediaKeyCode::PlayPause,
        term::MediaKeyCode::Reverse => MediaKeyCode::Reverse,
        term::MediaKeyCode::Stop => MediaKeyCode::Stop,
        term::MediaKeyCode::FastForward => MediaKeyCode::FastForward,
        term::MediaKeyCode::Rewind => MediaKeyCode::Rewind,
        term::MediaKeyCode::TrackNext => MediaKeyCode::TrackNext,
        term::MediaKeyCode::TrackPrevious => MediaKeyCode::TrackPrevious,
        term::MediaKeyCode::Record => MediaKeyCode::Record,
        term::MediaKeyCode::LowerVolume => MediaKeyCode::LowerVolume,
        term::MediaKeyCode::RaiseVolume => MediaKeyCode::RaiseVolume,
        term::MediaKeyCode::MuteVolume => MediaKeyCode::MuteVolume,
    }
}

fn modifier_key(m: term::ModifierKeyCode) -> ModifierKeyCode {
    match m {
        term::ModifierKeyCode::LeftShift => ModifierKeyCode::LeftShift,
        term::ModifierKeyCode::LeftControl => ModifierKeyCode::LeftControl,
        term::ModifierKeyCode::LeftAlt => ModifierKeyCode::LeftAlt,
        term::ModifierKeyCode::LeftSuper => ModifierKeyCode::LeftSuper,
        term::ModifierKeyCode::LeftHyper => ModifierKeyCode::LeftHyper,
        term::ModifierKeyCode::LeftMeta => ModifierKeyCode::LeftMeta,
        term::ModifierKeyCode::RightShift => ModifierKeyCode::RightShift,
        term::ModifierKeyCode::RightControl => ModifierKeyCode::RightControl,
        term::ModifierKeyCode::RightAlt => ModifierKeyCode::RightAlt,
        term::ModifierKeyCode::RightSuper => ModifierKeyCode::RightSuper,
        term::ModifierKeyCode::RightHyper => ModifierKeyCode::RightHyper,
        term::ModifierKeyCode::RightMeta => ModifierKeyCode::RightMeta,
        term::ModifierKeyCode::IsoLevel3Shift => ModifierKeyCode::IsoLevel3Shift,
        term::ModifierKeyCode::IsoLevel5Shift => ModifierKeyCode::IsoLevel5Shift,
    }
}

#[cfg(test)]
#[path = "terminal_input_tests.rs"]
mod tests;
