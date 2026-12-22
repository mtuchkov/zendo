//! The input of the terminals that depends on the screen of a program: a key in the mode of its
//! cursor keys, the mouse that it reports, and the wheel over its alternate screen
//! (docs/zendo/terminal/terminal-keys.md, docs/zendo/terminal/terminal-mouse.md); and the result
//! of a command as text for the input of a chat (docs/zendo/terminal/terminal-output.md).
use super::{Said, TermCmd, Terminals};
use crate::core::shared::session::output::Output;
use crate::text::terminal;
use ratatui::crossterm::event::{KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};

/// The mouse over a terminal, as `Msg::Mouse` tells it.
pub(super) struct Mouse {
    pub kind: MouseEventKind,
    pub mods: KeyModifiers,
    pub moved: (i32, i32),
    pub over: Option<(u16, u16, u16, u16)>,
}

impl Terminals {
    /// The program of slot `n` asks for the cursor keys of the application mode.
    fn app_cursor(&self, n: usize) -> bool {
        self.with_screen(n, |s| s.application_cursor())
            .unwrap_or(false)
    }

    /// A key for the program of slot `n`, in the mode of its cursor keys.
    pub(super) fn key(&mut self, n: usize, key: &KeyEvent, asks: &mut Vec<TermCmd>) {
        let bytes = terminal::key_bytes(key, self.app_cursor(n));
        self.write(n, &bytes, asks);
    }

    /// `lines` arrow keys for the program of slot `n` (TERM-44).
    pub(super) fn arrows(&mut self, n: usize, up: bool, lines: usize, asks: &mut Vec<TermCmd>) {
        let bytes = terminal::key_bytes(&terminal::arrow(up), self.app_cursor(n));
        self.write(n, &bytes.repeat(lines), asks);
    }

    /// The mouse over the slot on the full screen, else over the terminal in the chat pane. The
    /// program that got the press gets the drag and the release, also outside its screen, at the
    /// cell of its screen nearest to the pointer. A program that reports the mouse gets the event
    /// (TERM-43, TERM-47); the wheel over a program on the alternate screen that does not report
    /// it goes as arrow keys (TERM-44). None: the program does not take the event.
    pub(super) fn mouse(&mut self, m: &Mouse, asks: &mut Vec<TermCmd>) -> Option<Said> {
        let n = self.view.or(self.pane)?;
        let pressed = self
            .pressed
            .filter(|(slot, _)| *slot == n)
            .map(|(_, at)| at);
        if matches!(m.kind, MouseEventKind::Up(_)) {
            self.pressed = None;
        }
        let (column, row, size) = cell(pressed, m)?;
        let modes = |s: &vt100::Screen| (s.mouse_protocol_mode(), s.mouse_protocol_encoding());
        let (mode, encoding) = self.with_screen(n, modes)?;
        let event = MouseEvent {
            kind: m.kind,
            column,
            row,
            modifiers: m.mods,
        };
        let bytes = terminal::mouse_bytes(&event, mode, encoding);
        if !bytes.is_empty() {
            let press = matches!(m.kind, MouseEventKind::Down(_));
            if press {
                self.pressed = Some((n, (column, row, size.0, size.1)));
            }
            self.write(n, &bytes, asks);
            return Some(Said::MouseTaken { pressed: press });
        }
        let up = match m.kind {
            MouseEventKind::ScrollUp => true,
            MouseEventKind::ScrollDown => false,
            _ => return None,
        };
        let arrows = self.alternate(n) && mode == vt100::MouseProtocolMode::None;
        arrows.then_some(Said::Wheel { n, up })
    }

    /// The result of the last command of slot `n` as text for the input of a chat, with `name`,
    /// the name of its terminal (TERM-24, TERM-33).
    pub fn result_text(&self, n: usize, name: &str) -> Option<String> {
        self.result(n).map(|o| output_text(name, &o))
    }
}

/// The cell of the screen of the program for the mouse: under the pointer, or as near to it as
/// the screen goes for a pointer that left it after the press (`pressed`, the cell of the press
/// with the size of the screen); with the size of the screen.
fn cell(pressed: Option<(u16, u16, u16, u16)>, m: &Mouse) -> Option<(u16, u16, (u16, u16))> {
    let near = |from: u16, by: i32, size: u16| {
        (i32::from(from) + by).clamp(0, i32::from(size.saturating_sub(1))) as u16
    };
    match (pressed, m.over) {
        (Some((x, y, w, h)), _) => Some((near(x, m.moved.0, w), near(y, m.moved.1, h), (w, h))),
        (None, Some((x, y, w, h))) => Some((x, y, (w, h))),
        (None, None) => None,
    }
}

/// A result as text for the input: the terminal, the command, the exit code, the output
/// (TERM-27, TERM-30, TERM-32, TERM-33).
fn output_text(name: &str, o: &Output) -> String {
    let state = match (o.done, o.exit) {
        (false, _) => "runs, not complete: the output so far".to_string(),
        (true, Some(code)) => format!("exit {code}"),
        (true, None) => "exit code unknown".to_string(),
    };
    let dropped = if o.dropped > 0 {
        format!("\n({} earlier lines dropped)", o.dropped)
    } else {
        String::new()
    };
    format!(
        "Terminal {name}: `{}` · {state}{dropped}\n```text\n{}\n```\n",
        o.command, o.text
    )
}

#[cfg(test)]
#[path = "input_tests.rs"]
mod tests;
