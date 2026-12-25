//! The view of the terminals: the screen of a program as its last snapshot has it, which the
//! session view and the chat pane show (VIEW-1; docs/zendo/sessions-view.md,
//! docs/zendo/terminal/terminal-view.md).
use super::Terminals;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};

impl Terminals {
    /// Draw the screen of slot `n` into `area`; the place of the cursor, when the program shows
    /// it in the area. A slot without a snapshot draws nothing.
    pub fn draw(&self, f: &mut Frame, n: usize, area: Rect) -> Option<(u16, u16)> {
        self.with_screen(n, |s| paint(s, f.buffer_mut(), area))
            .flatten()
    }
}

fn color(c: vt100::Color) -> Color {
    match c {
        vt100::Color::Default => Color::Reset,
        vt100::Color::Idx(i) => Color::Indexed(i),
        vt100::Color::Rgb(r, g, b) => Color::Rgb(r, g, b),
    }
}

fn style(c: &vt100::Cell) -> Style {
    let marks = [
        (c.bold(), Modifier::BOLD),
        (c.dim(), Modifier::DIM),
        (c.italic(), Modifier::ITALIC),
        (c.underline(), Modifier::UNDERLINED),
        (c.inverse(), Modifier::REVERSED),
    ];
    marks.into_iter().filter(|(on, _)| *on).fold(
        Style::new().fg(color(c.fgcolor())).bg(color(c.bgcolor())),
        |s, (_, m)| s.add_modifier(m),
    )
}

/// Paint the screen of a session into `area`; the cursor, when the program shows it.
fn paint(s: &vt100::Screen, buf: &mut Buffer, area: Rect) -> Option<(u16, u16)> {
    let cells = (0..area.height).flat_map(|row| (0..area.width).map(move |col| (row, col)));
    for (row, col) in cells {
        let (Some(c), cell) = (s.cell(row, col), &mut buf[(area.x + col, area.y + row)]) else {
            continue;
        };
        if c.is_wide_continuation() {
            cell.reset();
            continue;
        }
        cell.set_symbol(if c.has_contents() { c.contents() } else { " " });
        cell.set_style(style(c));
    }
    let (row, col) = s.cursor_position();
    let shown = !s.hide_cursor() && s.scrollback() == 0 && row < area.height && col < area.width;
    shown.then_some((area.x + col, area.y + row))
}

#[cfg(test)]
#[path = "draw_tests.rs"]
mod tests;
