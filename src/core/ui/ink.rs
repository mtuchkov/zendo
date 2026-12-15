//! The colors of the inks: the one place where a row with no theme gets the styles of a theme
//! (MODEL-7). The layout of a row reads no theme; a new theme styles the same rows again.
use super::theme::{Theme, mix};
use crate::docs::delta;
use crate::text::ink::{Hue, Ink, Row};
use crate::text::markdown::TABLE_STRIPE;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use std::cell;

impl Hue {
    /// The color of the slot in the theme `t`; none for no color.
    pub fn color(self, t: &Theme) -> Option<Color> {
        Some(match self {
            Hue::None => return None,
            Hue::Fg => t.fg,
            Hue::Dim => t.dim,
            Hue::Line => t.line,
            Hue::Acc => t.acc,
            Hue::Acc2 => t.acc2,
            Hue::Add => t.add,
            Hue::Del => t.del,
            Hue::Bg => t.bg,
            Hue::Panel => t.panel,
            Hue::Sel => t.sel,
            Hue::Stripe => mix(t.bg, t.fg, TABLE_STRIPE),
            Hue::AddBg => delta::mix(t.bg, t.add, delta::ADD_BG),
            Hue::AddEm => delta::mix(t.bg, t.add, delta::ADD_EM),
            Hue::DelBg => delta::mix(t.bg, t.del, delta::DEL_BG),
            Hue::DelEm => delta::mix(t.bg, t.del, delta::DEL_EM),
        })
    }
}

impl Ink {
    /// The style of the ink in the theme `t`.
    pub fn style(self, t: &Theme) -> Style {
        let flags = [
            (self.bold, Modifier::BOLD),
            (self.italic, Modifier::ITALIC),
            (self.underline, Modifier::UNDERLINED),
            (self.crossed, Modifier::CROSSED_OUT),
        ];
        let mods = flags
            .into_iter()
            .filter(|(on, _)| *on)
            .fold(Modifier::empty(), |all, (_, m)| all | m);
        let style = Style {
            fg: self.fg.color(t),
            bg: self.bg.color(t),
            ..Style::new()
        };
        if mods.is_empty() {
            style
        } else {
            style.add_modifier(mods)
        }
    }
}

thread_local! {
    /// The rows that the view colored on this thread.
    static COLORED: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The rows that the view colored so far on this thread: a test sees that a draw colors the rows
/// of its window, not of the whole text (DOC-10, BUDGET-1).
pub fn rows_colored() -> usize {
    COLORED.get()
}

impl Row {
    /// The row in the colors of the theme `t`: a span for each piece, a kind of code over its ink.
    pub fn line(&self, t: &Theme) -> Line<'static> {
        COLORED.set(COLORED.get() + 1);
        let spans: Vec<Span<'static>> = self
            .pieces()
            .into_iter()
            .map(|(text, tone)| Span::styled(text, tone.kind.style(tone.ink.style(t), t)))
            .collect();
        Line::from(spans).style(self.fill.style(t))
    }
}

/// The rows in the colors of the theme `t`.
pub fn lines(rows: &[Row], t: &Theme) -> Vec<Line<'static>> {
    rows.iter().map(|row| row.line(t)).collect()
}

#[cfg(test)]
#[path = "ink_tests.rs"]
pub(crate) mod tests;
