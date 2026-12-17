//! The terminals as the core and the service of the terminals see them: the slots (which slot holds
//! an agent and which a shell, docs/zendo/terminal/terminal.md), and the bytes that a key, the mouse
//! and a paste send to the program of a terminal (xterm). The core, the service and the tests name
//! them alike.
use crate::core::shared::SESSIONS;
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use vt100::{MouseProtocolEncoding as Encoding, MouseProtocolMode as Mode};

/// The terminals: `F5` and four `[>]` (TERM-3).
pub const TERMINALS: usize = 5;

/// The slot of terminal `i`: 0 is `F5`, 1 to 4 are `[>]`.
pub fn shell(i: usize) -> usize {
    SESSIONS + i
}

/// The slots of the terminals: the Claude Code sessions of the five agent sessions, then the
/// shells of the five terminals (docs/zendo/terminal/terminal.md): slot `n` of a terminal is
/// `shell(i)`.
pub const SLOTS: usize = SESSIONS + TERMINALS + FORK_SLOTS;

/// The slots of the terminals of the forks, after the terminals (FORK-20).
pub const FORK_SLOTS: usize = 25;

/// Slot `n` holds Claude Code or Codex: of an agent session or of a fork; else a shell.
pub fn agent(n: usize) -> bool {
    !(SESSIONS..SESSIONS + TERMINALS).contains(&n)
}

/// The modifier parameter of xterm: 1 + shift + 2 alt + 4 ctrl.
fn modifier(m: KeyModifiers) -> u8 {
    1 + u8::from(m.contains(KeyModifiers::SHIFT))
        + 2 * u8::from(m.contains(KeyModifiers::ALT))
        + 4 * u8::from(m.contains(KeyModifiers::CONTROL))
}

/// A cursor key: `ESC [ A`, `ESC O A` in application cursor mode, `ESC [ 1 ; m A` with modifiers.
fn cursor(c: char, m: KeyModifiers, app: bool) -> Vec<u8> {
    match modifier(m) {
        1 if app => format!("\x1bO{c}"),
        1 => format!("\x1b[{c}"),
        p => format!("\x1b[1;{p}{c}"),
    }
    .into_bytes()
}

/// A key with a number: `ESC [ n ~`, `ESC [ n ; m ~` with modifiers.
fn tilde(n: u8, m: KeyModifiers) -> Vec<u8> {
    match modifier(m) {
        1 => format!("\x1b[{n}~"),
        p => format!("\x1b[{n};{p}~"),
    }
    .into_bytes()
}

fn function(n: u8, m: KeyModifiers) -> Vec<u8> {
    match n {
        1..=4 => format!("\x1bO{}", (b'P' + n - 1) as char).into_bytes(),
        5 => tilde(15, m),
        6..=10 => tilde(n + 11, m),
        11 | 12 => tilde(n + 12, m),
        _ => Vec::new(),
    }
}

fn char_key(c: char, m: KeyModifiers) -> Vec<u8> {
    let mut out = Vec::new();
    if m.contains(KeyModifiers::ALT) {
        out.push(0x1b);
    }
    if m.contains(KeyModifiers::CONTROL) {
        match c {
            ' ' | '@' | '2' => out.push(0),
            'a'..='z' | 'A'..='Z' => out.push(c.to_ascii_lowercase() as u8 & 0x1f),
            '[' | '3' => out.push(0x1b),
            '\\' | '4' => out.push(0x1c),
            ']' | '5' => out.push(0x1d),
            '^' | '6' => out.push(0x1e),
            '_' | '-' | '7' => out.push(0x1f),
            '?' | '8' => out.push(0x7f),
            _ => out.extend(c.to_string().bytes()),
        }
    } else {
        out.extend(c.to_string().bytes());
    }
    out
}

/// The arrow key up or down that a turn of the wheel is for a program without the mouse.
pub fn arrow(up: bool) -> KeyEvent {
    KeyEvent::new(
        if up { KeyCode::Up } else { KeyCode::Down },
        KeyModifiers::NONE,
    )
}

/// The bytes of a key. `app_cursor`: the program set the application cursor mode.
pub fn key_bytes(k: &KeyEvent, app_cursor: bool) -> Vec<u8> {
    let m = k.modifiers;
    let alt = |b: &[u8]| {
        if m.contains(KeyModifiers::ALT) {
            [&[0x1b], b].concat()
        } else {
            b.to_vec()
        }
    };
    match k.code {
        KeyCode::Char(c) => char_key(c, m),
        // Shift-enter and alt-enter: a new line in Claude Code.
        KeyCode::Enter if m.intersects(KeyModifiers::SHIFT | KeyModifiers::ALT) => {
            b"\x1b\r".to_vec()
        }
        KeyCode::Enter => b"\r".to_vec(),
        KeyCode::Tab if m.contains(KeyModifiers::SHIFT) => b"\x1b[Z".to_vec(),
        KeyCode::Tab => b"\t".to_vec(),
        KeyCode::BackTab => b"\x1b[Z".to_vec(),
        KeyCode::Backspace if m.contains(KeyModifiers::CONTROL) => alt(&[0x08]),
        KeyCode::Backspace => alt(&[0x7f]),
        KeyCode::Esc => vec![0x1b],
        KeyCode::Up => cursor('A', m, app_cursor),
        KeyCode::Down => cursor('B', m, app_cursor),
        KeyCode::Right => cursor('C', m, app_cursor),
        KeyCode::Left => cursor('D', m, app_cursor),
        KeyCode::Home => cursor('H', m, app_cursor),
        KeyCode::End => cursor('F', m, app_cursor),
        KeyCode::Insert => tilde(2, m),
        KeyCode::Delete => tilde(3, m),
        KeyCode::PageUp => tilde(5, m),
        KeyCode::PageDown => tilde(6, m),
        KeyCode::F(n) => function(n, m),
        _ => Vec::new(),
    }
}

/// Pasted text, in brackets when the program turned bracketed paste on.
pub fn paste(s: &str, bracketed: bool) -> Vec<u8> {
    if bracketed {
        format!("\x1b[200~{s}\x1b[201~").into_bytes()
    } else {
        s.as_bytes().to_vec()
    }
}

/// The flag of a move with or without a button, and the base of the wheel.
const MOTION: u16 = 32;
const WHEEL: u16 = 64;
/// The button number of a release, where the encoding does not name the button.
const RELEASE: u16 = 3;

fn button(b: MouseButton) -> u16 {
    match b {
        MouseButton::Left => 0,
        MouseButton::Middle => 1,
        MouseButton::Right => 2,
    }
}

/// The button code of xterm, and whether the event is a release; `None`: `mode` does not report it.
fn code(kind: MouseEventKind, mode: Mode) -> Option<(u16, bool)> {
    let level = match mode {
        Mode::None => return None,
        Mode::Press => 0,
        Mode::PressRelease => 1,
        Mode::ButtonMotion => 2,
        Mode::AnyMotion => 3,
    };
    let (code, release, needs) = match kind {
        MouseEventKind::Down(b) => (button(b), false, 0),
        MouseEventKind::ScrollUp => (WHEEL, false, 0),
        MouseEventKind::ScrollDown => (WHEEL + 1, false, 0),
        MouseEventKind::ScrollLeft => (WHEEL + 2, false, 0),
        MouseEventKind::ScrollRight => (WHEEL + 3, false, 0),
        MouseEventKind::Up(b) => (button(b), true, 1),
        MouseEventKind::Drag(b) => (button(b) + MOTION, false, 2),
        MouseEventKind::Moved => (RELEASE + MOTION, false, 3),
    };
    (level >= needs).then_some((code, release))
}

fn modifiers(m: KeyModifiers) -> u16 {
    4 * u16::from(m.contains(KeyModifiers::SHIFT))
        + 8 * u16::from(m.contains(KeyModifiers::ALT))
        + 16 * u16::from(m.contains(KeyModifiers::CONTROL))
}

/// One value of the old encodings: the value plus 32, as a byte, or as a char in UTF-8. `None`:
/// the value is too large for the encoding.
fn value(v: u16, utf8: bool) -> Option<Vec<u8>> {
    let v = u32::from(v) + 32;
    match (utf8, v) {
        (_, ..=127) => Some(vec![v as u8]),
        (false, ..=255) => Some(vec![v as u8]),
        (true, ..=2047) => char::from_u32(v).map(|c| c.to_string().into_bytes()),
        _ => None,
    }
}

/// The bytes of mouse event `m` for a program with `mode` and `encoding`; `m` has the cell on the
/// screen of the program, from 0. Empty: the program does not get this event.
pub fn mouse_bytes(m: &MouseEvent, mode: Mode, encoding: Encoding) -> Vec<u8> {
    let Some((code, release)) = code(m.kind, mode) else {
        return Vec::new();
    };
    let code = code + modifiers(m.modifiers);
    let (x, y) = (m.column + 1, m.row + 1);
    if encoding == Encoding::Sgr {
        return format!("\x1b[<{code};{x};{y}{}", if release { 'm' } else { 'M' }).into_bytes();
    }
    let utf8 = encoding == Encoding::Utf8;
    let code = if release {
        RELEASE + modifiers(m.modifiers)
    } else {
        code
    };
    let parts = [value(code, utf8), value(x, utf8), value(y, utf8)];
    if parts.iter().any(Option::is_none) {
        return Vec::new();
    }
    [b"\x1b[M".to_vec()]
        .into_iter()
        .chain(parts.into_iter().flatten())
        .flatten()
        .collect()
}

#[cfg(test)]
#[path = "terminal_keys_tests.rs"]
mod keys_tests;

#[cfg(test)]
#[path = "terminal_mouse_tests.rs"]
mod mouse_tests;
