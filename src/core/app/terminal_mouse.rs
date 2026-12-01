//! The mouse over a terminal or a Claude Code session, in the chat pane or on the full screen
//! (docs/zendo/terminal/terminal-mouse.md).
use super::*;
use crate::session::{keys, mouse};

impl App {
    /// Give the event to the program of the session under the pointer: a program that reports the
    /// mouse gets the event (TERM-43), and the wheel over a program on the alternate screen is
    /// arrow keys (TERM-44). False: the program does not take the event, it is for zendo.
    pub(crate) fn mouse_to_program(&mut self, p: &Pointed) -> bool {
        let Some(n) = self.agent.cli.view.or(self.agent.cli.pane) else { return false };
        // The program that got the press gets the drag and the release, also outside its screen.
        let pressed = self.agent.cli.pressed.filter(|(slot, _)| *slot == n).map(|(_, at)| at);
        if matches!(p.kind, MouseEventKind::Up(_)) {
            crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Pressed(None)));
        }
        let over = p.region().filter(|(region, _)| *region == Region::Panel).map(|(_, at)| (at.x, at.y, at.width, at.height));
        // The cell of the screen of the program: under the pointer, or as near to it as its
        // screen goes for a pointer that left it after the press.
        let near = |from: u16, by: i32, size: u16| (i32::from(from) + by).clamp(0, i32::from(size.saturating_sub(1))) as u16;
        let (column, row, size) = match (pressed, over) {
            (Some((x, y, w, h)), _) => (near(x, p.moved.0, w), near(y, p.moved.1, h), (w, h)),
            (None, Some((x, y, w, h))) => (x, y, (w, h)),
            (None, None) => return false,
        };
        let modes = |s: &vt100::Screen| (s.mouse_protocol_mode(), s.mouse_protocol_encoding(), s.application_cursor());
        let Some((mode, encoding, app_cursor)) = self.agent.cli.with_screen(n, modes) else { return false };
        let alternate = self.agent.cli.alternate(n);
        let bytes = mouse::encode(&MouseEvent { kind: p.kind, column, row, modifiers: p.mods }, mode, encoding);
        if !bytes.is_empty() {
            if matches!(p.kind, MouseEventKind::Down(_)) {
                press_in_session(self, n, (column, row, size.0, size.1));
            }
            crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Write { n, bytes }));
            return true;
        }
        let key = match p.kind {
            MouseEventKind::ScrollUp => crate::session::keys::arrow(true),
            MouseEventKind::ScrollDown => crate::session::keys::arrow(false),
            _ => return false,
        };
        if !alternate || mode != vt100::MouseProtocolMode::None {
            return false;
        }
        let lines = self.pointer.scroll_step(self.now.instant);
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Write { n, bytes: keys::encode(&key, app_cursor).repeat(lines) }));
        true
    }

    /// The mouse on the full screen of a session whose program does not take it: the wheel scrolls
    /// through the lines that left the screen (TERM-45), and a drag selects text (TERM-46).
    pub(crate) fn mouse_cli(&mut self, n: usize, p: &Pointed) {
        match p.kind {
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                self.pointer.clear();
                crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Scroll { n, up: p.kind == MouseEventKind::ScrollUp }));
            }
            MouseEventKind::Down(MouseButton::Left) => {
                let start = |(region, at): (Region, &Under)| Selection::start(region, Rect::new(0, 0, at.width, at.height), at.x, at.y).with(p.mods);
                self.pointer.press(p.region().map(start));
            }
            MouseEventKind::Drag(MouseButton::Left) => self.drag_selection(p),
            MouseEventKind::Up(MouseButton::Left) => self.end_selection(p.mods),
            _ => {}
        }
    }
}

/// The program of session `n` got the press of a button at the cell `at` of its screen, of
/// the size in `at`: it has the mouse until the release, and a terminal in the chat pane gets
/// the keys, as after a click in the transcript (TERM-47).
fn press_in_session(app: &mut App, n: usize, at: (u16, u16, u16, u16)) {
    crate::app::events::agent_msg(app, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Pressed(Some((n, at)))));
    app.pointer.clear();
    if app.agent.cli.view.is_none() && !app.picker.open {
        app.focus = Focus::Claude;
    }
}
