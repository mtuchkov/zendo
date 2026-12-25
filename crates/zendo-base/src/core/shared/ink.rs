//! The colors of the inks: the one place where a row with no theme gets the styles of a theme
//! (MODEL-7). The layout of a row reads no theme; a new theme styles the same rows again.
use super::theme::{Theme, mix};
use crate::text::counts;
use crate::text::ink::{Hue, Ink, Row};
use crate::text::markdown::TABLE_STRIPE;
use ratatui_core::style::{Color, Modifier, Style};
use ratatui_core::text::{Line, Span};

/// The mix of the theme's background with the color of a removed line, of its changed words, of
/// an added line and of its changed words: the theme gives the slots `Hue::DelBg`
/// and the others these colors (WORK-5).
pub const DEL_BG: f32 = 0.20;
pub const DEL_EM: f32 = 0.42;
pub const ADD_BG: f32 = 0.18;
pub const ADD_EM: f32 = 0.40;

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
            Hue::AddBg => mix(t.bg, t.add, ADD_BG),
            Hue::AddEm => mix(t.bg, t.add, ADD_EM),
            Hue::DelBg => mix(t.bg, t.del, DEL_BG),
            Hue::DelEm => mix(t.bg, t.del, DEL_EM),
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

impl Row {
    /// The row in the colors of the theme `t`: a span for each piece, a kind of code over its ink.
    pub fn line(&self, t: &Theme) -> Line<'static> {
        counts::row_colored();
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
mod tests;

/// The rows of a window of the transcript as the draw makes them, from its first row, with what
/// each row holds in rows of the transcript.
#[derive(Clone, Default)]
pub struct Rows {
    pub lines: Vec<Line<'static>>,
    /// The shell blocks: their first row, the row after them, their command.
    pub blocks: Vec<(usize, usize, String)>,
    /// The steps: their row, their item, and the step in it.
    pub steps: Vec<(usize, usize, Option<usize>)>,
    /// The chips of the messages of the user: the row, the first column, the width, the text.
    pub chips: Vec<(usize, u16, u16, String)>,
}
