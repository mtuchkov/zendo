//! A one-line text field on the screen: its text, with the selection in the selection color (TEXT-2).
use crate::core::shared::theme::Theme;
use crate::text::field::Field;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use std::ops::Range;
use unicode_width::UnicodeWidthStr;

/// The spans of a field: the text in `style`, the selection in `sel`.
pub(in crate::core) fn spans(f: &Field, style: Style, sel: Style) -> Vec<Span<'static>> {
    text_spans(f.text(), f.selection(), style, sel)
}

/// The spans of the text of a field with its selection `selection`, in chars: the text in
/// `style`, the selection in `sel`.
pub(in crate::core) fn text_spans(
    text: &str,
    selection: Option<(usize, usize)>,
    style: Style,
    sel: Style,
) -> Vec<Span<'static>> {
    let chars: Vec<char> = text.chars().collect();
    let (a, b) = selection.unwrap_or((chars.len(), chars.len()));
    let part = |r: Range<usize>| chars[r].iter().collect::<String>();
    [
        (part(0..a), style),
        (part(a..b), sel),
        (part(b..chars.len()), style),
    ]
    .into_iter()
    .filter(|(t, _)| !t.is_empty())
    .map(|(t, s)| Span::styled(t, s))
    .collect()
}

/// `spans` with the chars `a..b` of their text on the background `bg`, as a selection shows
/// (TEXT-2, CLAUDE-86).
pub(in crate::core) fn lit(
    spans: Vec<Span<'static>>,
    (a, b): (usize, usize),
    bg: Color,
) -> Vec<Span<'static>> {
    let mut at = 0;
    spans
        .into_iter()
        .flat_map(|s| {
            let chars: Vec<char> = s.content.chars().collect();
            let (from, n) = (at, chars.len());
            at += n;
            let cut = |x: usize| x.clamp(from, from + n) - from;
            let (i, j) = (cut(a), cut(b));
            let part = |r: Range<usize>| chars[r].iter().collect::<String>();
            [
                (part(0..i), s.style),
                (part(i..j), s.style.bg(bg)),
                (part(j..n), s.style),
            ]
            .into_iter()
            .filter(|(t, _)| !t.is_empty())
            .map(|(t, st)| Span::styled(t, st))
            .collect::<Vec<_>>()
        })
        .collect()
}

/// The query line of a search box of width `w` in `boxr`: `/`, the field and its cursor, and `note`
/// at the right end.
pub(in crate::core) fn draw_query(
    f: &mut Frame,
    t: &Theme,
    boxr: Rect,
    q: &Field,
    note: Span<'static>,
) {
    let pad = (boxr.width as usize).saturating_sub(q.width() + note.content.width() + 8);
    let mut line = vec![Span::styled("  / ", Style::new().fg(t.acc))];
    line.extend(spans(q, Style::new(), Style::new().bg(t.sel)));
    line.extend([Span::raw(" ".repeat(pad)), note]);
    f.render_widget(
        Paragraph::new(Line::from(line)),
        Rect {
            y: boxr.y + 1,
            height: 1,
            ..boxr
        },
    );
    f.set_cursor_position((boxr.x + 4 + q.cursor_width() as u16, boxr.y + 1));
}
