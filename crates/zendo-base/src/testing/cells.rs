//! The cells of rows for the tests of the renders: the chars of lines with their styles, and the
//! check that rows with no theme are the lines of a render in a theme (MODEL-7, VIEW-4).
use crate::core::shared::ink::lines;
use crate::core::shared::theme::Theme;
use crate::text::highlight::Kind;
use crate::text::ink::Row;
use ratatui_core::buffer::Buffer;
use ratatui_core::layout::Rect;
use ratatui_core::text::{Line, Span};
use ratatui_core::widgets::Widget;
use ratatui_core::{style, text};
use ratatui_widgets::paragraph::Paragraph;
use unicode_width::UnicodeWidthStr;

/// The chars of the lines `lines` with the style of each, the style of a line under the style of
/// its span: lines with the same cells draw the same, whatever their spans.
pub fn styled_chars(lines: &[text::Line]) -> Vec<Vec<(char, style::Style)>> {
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
pub fn assert_cells(rows: &[Row], want: &[Line<'static>], t: &Theme, what: &str) {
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
