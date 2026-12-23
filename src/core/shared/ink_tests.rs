//! The styles of the inks in each theme (MODEL-7), and the cells of rows for the tests of the
//! renders.
use super::{Hue, Ink, Line, Modifier, Row, Span, Style, TABLE_STRIPE, Theme, lines, mix};
use crate::core::shared::theme::THEMES;
use crate::text::highlight::Kind;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::{Paragraph, Widget};
use ratatui::{style, text};
use unicode_width::UnicodeWidthStr;

/// The chars of the lines `lines` with the style of each, the style of a line under the style of
/// its span: lines with the same cells draw the same, whatever their spans.
pub(crate) fn styled_chars(lines: &[text::Line]) -> Vec<Vec<(char, style::Style)>> {
    let line = |l: &text::Line| {
        l.spans
            .iter()
            .flat_map(|s| s.content.chars().map(move |c| (c, l.style.patch(s.style))))
            .collect()
    };
    lines.iter().map(line).collect()
}

/// The line of a row in the theme `t`, from its ranges alone: the chars of each range of an ink,
/// with the kind of the code range that holds them.
fn line_of_ranges(row: &Row, t: &Theme) -> Line<'static> {
    let chars: Vec<char> = row.text.chars().collect();
    let kind = |a: usize, b: usize| {
        row.kinds
            .iter()
            .find(|k| k.0 <= a && b <= k.1 && a < b)
            .map_or(Kind::Plain, |k| k.2)
    };
    let spans: Vec<Span<'static>> = row
        .inks
        .iter()
        .map(|&(a, b, ink)| {
            Span::styled(
                chars[a..b].iter().collect::<String>(),
                kind(a, b).style(ink.style(t), t),
            )
        })
        .collect();
    Line::from(spans).style(row.fill.style(t))
}

/// The cells of `lines` on a screen as wide as its widest line.
fn cells(lines: &[Line<'static>]) -> Buffer {
    let width = lines
        .iter()
        .map(|l| l.spans.iter().map(|s| s.content.width()).sum::<usize>())
        .max()
        .unwrap_or(0)
        .max(1);
    let mut buf = Buffer::empty(Rect::new(0, 0, width as u16, lines.len().max(1) as u16));
    Paragraph::new(lines.to_vec()).render(buf.area, &mut buf);
    buf
}

/// MODEL-7, VIEW-4: the rows with no theme, in the colors of `t`, are the lines `want` of the
/// render in that theme: each cell with its style, and the ranges of each row cover its text in
/// order with no gap.
pub(crate) fn assert_cells(rows: &[Row], want: &[Line<'static>], t: &Theme, what: &str) {
    for row in rows {
        let ends = row
            .inks
            .iter()
            .try_fold(0, |at, r| (at == r.0 && r.0 <= r.1).then_some(r.1));
        assert_eq!(
            ends,
            Some(row.text.chars().count()),
            "the ranges cover the row, {what}: {row:?}"
        );
        assert!(
            row.kinds
                .iter()
                .all(|k| row.inks.iter().any(|r| (r.0, r.1) == (k.0, k.1))),
            "a kind is the kind of a piece, {what}: {row:?}"
        );
    }
    assert_eq!(rows.len(), want.len(), "the count of the rows, {what}");
    let from_ranges: Vec<Line<'static>> = rows.iter().map(|row| line_of_ranges(row, t)).collect();
    assert_eq!(
        cells(&from_ranges),
        cells(want),
        "the cells, theme {}, {what}",
        t.name
    );
    assert_eq!(lines(rows, t), want, "the spans, theme {}, {what}", t.name);
}

// MODEL-7: an ink is a style of the theme: the colors of its slots and its modifiers; no ink is
// no style, and the stripe of a table is the mix of the page and the text (NOTE-34).
#[test]
fn an_ink_is_a_style_of_each_theme() {
    for t in &THEMES {
        assert_eq!(Ink::default().style(t), Style::new());
        assert_eq!(
            Ink::of(Hue::Acc).bold().style(t),
            Style::new().fg(t.acc).add_modifier(Modifier::BOLD)
        );
        assert_eq!(
            Ink::of(Hue::Bg).bg(Hue::Acc2).style(t),
            Style::new().fg(t.bg).bg(t.acc2)
        );
        assert_eq!(
            Ink::of(Hue::Del).crossed().italic().underlined().style(t),
            Style::new()
                .fg(t.del)
                .add_modifier(Modifier::CROSSED_OUT | Modifier::ITALIC | Modifier::UNDERLINED)
        );
        assert_eq!(
            Ink::default().bg(Hue::Stripe).style(t),
            Style::new().bg(mix(t.bg, t.fg, TABLE_STRIPE))
        );
        let slots = [
            (Hue::Fg, t.fg),
            (Hue::Dim, t.dim),
            (Hue::Line, t.line),
            (Hue::Acc, t.acc),
            (Hue::Acc2, t.acc2),
            (Hue::Add, t.add),
            (Hue::Del, t.del),
            (Hue::Bg, t.bg),
            (Hue::Panel, t.panel),
            (Hue::Sel, t.sel),
        ];
        assert!(
            slots
                .iter()
                .all(|(hue, color)| hue.color(t) == Some(*color))
        );
    }
}

// MODEL-7: a row is a line of the theme: a span for each piece, the fill as the style of the
// line, and a kind of code over the ink of its piece.
#[test]
fn a_row_is_a_line_of_the_theme() {
    use crate::text::ink::{Tone, piece};
    let t = &THEMES[1];
    let code = (
        "fn".to_string(),
        Tone {
            ink: Ink::of(Hue::Fg).bg(Hue::Panel),
            kind: Kind::Keyword,
        },
    );
    let row =
        Row::of(vec![piece("  ", Ink::default()), code]).filled(Ink::default().bg(Hue::Panel));
    let want = Line::from(vec![
        Span::raw("  "),
        Span::styled("fn", Style::new().fg(t.acc).bg(t.panel)),
    ])
    .style(Style::new().bg(t.panel));
    assert_eq!(row.line(t), want);
    assert_cells(
        &[row, Row::default()],
        &[want, Line::raw("")],
        t,
        "a row of code",
    );
}

// WORK-5: the backgrounds of the added and removed lines of the delta and of their changed words
// are the mixes of the background of each theme with its color of added and of removed text.
#[test]
fn the_hues_of_the_delta_mix_the_colors_of_the_theme() {
    use crate::docs::delta::{ADD_BG, ADD_EM, DEL_BG, DEL_EM, mix};
    for t in THEMES.iter() {
        let want = [
            (Hue::AddBg, mix(t.bg, t.add, ADD_BG)),
            (Hue::AddEm, mix(t.bg, t.add, ADD_EM)),
            (Hue::DelBg, mix(t.bg, t.del, DEL_BG)),
            (Hue::DelEm, mix(t.bg, t.del, DEL_EM)),
        ];
        for (hue, color) in want {
            assert_eq!(hue.color(t), Some(color), "{} {hue:?}", t.name);
        }
    }
}
