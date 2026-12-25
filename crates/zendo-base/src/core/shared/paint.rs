//! The backgrounds of the rows that a view draws, as pure functions of the theme and the rows: the
//! cursor line, the selection, the occurrences of a name (NAV-28) and the confusing rows of a
//! review, and the arrow of "say it here". No model and no decision: the views of the root and of
//! the editor share them.
use super::At;
use super::theme::{Theme, mix};
use crate::text::decor::Decor;
use crate::text::editor;
use ratatui_core::layout::Rect;
use ratatui_core::style::{Color, Modifier, Style};
use ratatui_core::terminal::Frame;
use ratatui_core::text::{Line, Span};
use ratatui_widgets::paragraph::Paragraph;
use unicode_width::UnicodeWidthStr;

/// What a draw of the rows of a chat colors them with: the theme, the cache of the view with the
/// kinds of the code of the messages (DOC-3), and the time of the clocks and the places (VIEW-8).
#[derive(Clone, Copy)]
pub struct ChatLook<'a> {
    pub theme: &'a Theme,
    pub decor: &'a Decor,
    pub now: At,
}

/// The background of the cursor line: clearly brighter (or darker, on a light theme) than the page.
pub fn cursor_line(t: &Theme) -> Color {
    mix(t.bg, t.fg, 0.16)
}

/// The mix of the background of the theme with its second accent in the selection color of the
/// text, and in its dim form.
pub const SELECTION: f32 = 0.42;
pub const SELECTION_DIM: f32 = 0.21;

/// The selection color of the text, and its dim form.
pub fn selection_bg(t: &Theme, dim: bool) -> Color {
    mix(t.bg, t.acc2, if dim { SELECTION_DIM } else { SELECTION })
}

/// The background of an occurrence of the name under the cursor: the selection color where the
/// name is written, the dim selection color where it is read (NAV-28).
pub fn occurrence_bg(t: &Theme, write: bool) -> Color {
    selection_bg(t, !write)
}

/// An occurrence on the screen: its row, its chars or cells `from..to`, and whether it is written.
pub type Mark = (usize, usize, usize, bool);

/// What the screen lends a view of a document to draw with: the theme of the marks, the theme of
/// the colors of the rows, and the cache of the view with the highlight of code (DOC-3, DOC-10).
/// Read mode colors its rows with the theme of the marks.
#[derive(Clone, Copy)]
pub struct Styles<'a> {
    pub theme: &'a Theme,
    pub ink: &'a Theme,
    pub decor: &'a Decor,
}

/// The backgrounds of the occurrences `marks` of the row `row`, by the chars of the row: the
/// text and its colors stay (NAV-28).
pub fn paint_marks(l: Line<'static>, row: usize, marks: &[Mark], t: &Theme) -> Line<'static> {
    marks
        .iter()
        .filter(|m| m.0 == row)
        .fold(l, |l, &(_, from, to, write)| {
            paint(l, from, to, occurrence_bg(t, write))
        })
}

/// The chars of the cells `from..to` of a line.
pub fn chars_of_cells(l: &Line, from: usize, to: usize) -> (usize, usize) {
    let mut x = 0;
    let ends: Vec<usize> = l
        .spans
        .iter()
        .flat_map(|s| s.content.chars())
        .map(|c| {
            x += editor::char_width(c);
            x
        })
        .collect();
    let at = |cell: usize| ends.iter().take_while(|end| **end <= cell).count();
    (at(from), at(to))
}

/// The backgrounds of the occurrences of the row `row`, whose marks count in cells (NAV-28).
pub fn occurrences_on(l: Line<'static>, row: usize, cells: &[Mark], t: &Theme) -> Line<'static> {
    let chars: Vec<Mark> = cells
        .iter()
        .filter(|m| m.0 == row)
        .map(|&(row, a, b, write)| {
            let (from, to) = chars_of_cells(&l, a, b);
            (row, from, to, write)
        })
        .collect();
    paint_marks(l, row, &chars, t)
}

/// The same line with a background on every span, across the whole width.
pub fn tint(l: Line<'static>, bg: Color, width: usize) -> Line<'static> {
    let mut spans = l
        .spans
        .into_iter()
        .map(|s| {
            let st = s.style.bg(bg);
            s.style(st)
        })
        .collect::<Vec<_>>();
    let used: usize = spans.iter().map(|s| s.content.width()).sum();
    if used < width {
        spans.push(Span::styled(" ".repeat(width - used), Style::new().bg(bg)));
    }
    Line {
        spans,
        style: l.style.bg(bg),
        alignment: l.alignment,
    }
}

/// The same as `tint`, but a span with a background of its own, such as a chip, keeps it.
pub fn tint_keep(l: Line<'static>, bg: Color, width: usize) -> Line<'static> {
    let own = |s: &Span| s.style.bg.is_some_and(|b| Some(b) != l.style.bg);
    let (keep, line): (Vec<bool>, Line<'static>) = (l.spans.iter().map(own).collect(), l.clone());
    let mut out = tint(line, bg, width);
    out.spans
        .iter_mut()
        .zip(&l.spans)
        .zip(keep)
        .filter(|(_, k)| *k)
        .for_each(|((o, s), _)| o.style.bg = s.style.bg);
    out
}

/// Give the chars `from..to` of a line a background; past the end, one cell shows it.
pub fn paint(l: Line<'static>, from: usize, to: usize, bg: Color) -> Line<'static> {
    let mut out = Vec::new();
    let mut pos = 0;
    for s in l.spans {
        let chars: Vec<char> = s.content.chars().collect();
        let n = chars.len();
        let (a, b) = (from.clamp(pos, pos + n) - pos, to.clamp(pos, pos + n) - pos);
        if a >= b {
            out.push(s);
        } else {
            let part = |x: usize, y: usize| chars[x..y].iter().collect::<String>();
            if a > 0 {
                out.push(Span::styled(part(0, a), s.style));
            }
            out.push(Span::styled(part(a, b), s.style.bg(bg)));
            if b < n {
                out.push(Span::styled(part(b, n), s.style));
            }
        }
        pos += n;
    }
    if from >= pos && to > from {
        out.push(Span::styled(" ", Style::new().bg(bg)));
    }
    Line {
        spans: out,
        style: l.style,
        alignment: l.alignment,
    }
}

/// The color of a confusing row.
pub fn confusing(t: &Theme) -> Color {
    mix(t.bg, t.del, 0.22)
}

/// The rows of the source lines `lines` (the confusing lines of a review): `rows` has the first
/// row of each source line from the line `line0`; `end` is the row after the last of them.
pub fn confusing_in(
    lines: impl Iterator<Item = usize>,
    (line0, rows): (usize, &[usize]),
    end: usize,
) -> Vec<usize> {
    lines
        .filter_map(|l| l.checked_sub(line0))
        .filter_map(|l| {
            rows.get(l)
                .map(|a| (*a, rows.get(l + 1).copied().unwrap_or(end).max(a + 1)))
        })
        .flat_map(|(a, b)| a..b)
        .collect()
}

/// The arrow of "say it here": in the empty space left of the marked row `row` of the column
/// `col`, whose first row on the screen is `scroll`.
pub fn say_arrow(
    f: &mut Frame,
    t: &Theme,
    (area, col): (Rect, Rect),
    (row, scroll): (usize, usize),
) {
    let h = col.height as usize;
    if row < scroll || row >= scroll + h || col.x < area.x + 2 {
        return;
    }
    let y = col.y + (row - scroll) as u16;
    let arrow = Span::styled("→", Style::new().fg(t.acc).add_modifier(Modifier::BOLD));
    f.render_widget(
        Paragraph::new(Line::from(arrow)),
        Rect {
            x: col.x - 2,
            y,
            width: 1,
            height: 1,
        },
    );
}
