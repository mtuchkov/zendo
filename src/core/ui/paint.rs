//! Backgrounds: the cursor line, the selection, and the area past the word limit.
use super::{
    App, Block, Cache, Color, Frame, Line, Modifier, Paragraph, Rect, Span, Style, Theme,
    UnicodeWidthStr, delta, markdown,
};
use crate::core::app::info;
use crate::keys::Pane;
use crate::text::editor;

/// From the row of the word after the limit down, the whole pane is slightly red; the left margin
/// says why, and how to split the document.
pub(crate) fn draw_over_limit(
    f: &mut Frame,
    app: &App,
    fr: &Cache,
    t: &Theme,
    area: Rect,
    col: Rect,
    y0: u16,
) {
    let y0 = y0.max(area.y);
    if y0 >= area.bottom() {
        return;
    }
    let red = delta::mix(t.bg, t.del, 0.10);
    f.render_widget(
        Block::new().style(Style::new().bg(red)),
        Rect {
            y: y0,
            height: area.bottom() - y0,
            ..area
        },
    );
    let margin = col.x.saturating_sub(area.x);
    if margin < 14 {
        return;
    }
    let w = (margin - 3) as usize;
    let key = app.keys.first(Pane::Read, "split");
    let text = vec![
        Line::styled(
            format!("{} words", fr.word_count),
            Style::new().fg(t.del).add_modifier(Modifier::BOLD),
        ),
        Line::styled(format!("over {}", fr.word_limit), Style::new().fg(t.del)),
        Line::raw(""),
    ];
    let mut text = text;
    text.extend(markdown::wrap(
        vec![Span::styled(
            format!(
                "{key} split it with {}, keep the altitude",
                info::names(app).agent
            ),
            Style::new().fg(t.dim),
        )],
        w,
        "",
        "",
    ));
    let h = (text.len() as u16).min(area.bottom() - y0);
    f.render_widget(
        Paragraph::new(text),
        Rect {
            x: area.x + 1,
            y: y0,
            width: margin - 2,
            height: h,
        },
    );
}

/// The background of the cursor line: clearly brighter (or darker, on a light theme) than the page.
pub fn cursor_line(t: &Theme) -> Color {
    delta::mix(t.bg, t.fg, 0.16)
}

/// The mix of the background of the theme with its second accent in the selection color of the
/// text, and in its dim form.
pub const SELECTION: f32 = 0.42;
pub const SELECTION_DIM: f32 = 0.21;

/// The selection color of the text, and its dim form.
pub(crate) fn selection_bg(t: &Theme, dim: bool) -> Color {
    delta::mix(t.bg, t.acc2, if dim { SELECTION_DIM } else { SELECTION })
}

/// The background of an occurrence of the name under the cursor: the selection color where the
/// name is written, the dim selection color where it is read (NAV-28).
pub(crate) fn occurrence_bg(t: &Theme, write: bool) -> Color {
    selection_bg(t, !write)
}

/// An occurrence on the screen: its row, its chars or cells `from..to`, and whether it is written.
pub(crate) type Mark = (usize, usize, usize, bool);

/// The backgrounds of the occurrences `marks` of the row `row`, by the chars of the row: the
/// text and its colors stay (NAV-28).
pub(crate) fn paint_marks(
    l: Line<'static>,
    row: usize,
    marks: &[Mark],
    t: &Theme,
) -> Line<'static> {
    marks
        .iter()
        .filter(|m| m.0 == row)
        .fold(l, |l, &(_, from, to, write)| {
            paint(l, from, to, occurrence_bg(t, write))
        })
}

/// The chars of the cells `from..to` of a line.
pub(crate) fn chars_of_cells(l: &Line, from: usize, to: usize) -> (usize, usize) {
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
pub(crate) fn occurrences_on(
    l: Line<'static>,
    row: usize,
    cells: &[Mark],
    t: &Theme,
) -> Line<'static> {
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
pub(crate) fn tint(l: Line<'static>, bg: Color, width: usize) -> Line<'static> {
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
pub(crate) fn tint_keep(l: Line<'static>, bg: Color, width: usize) -> Line<'static> {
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
