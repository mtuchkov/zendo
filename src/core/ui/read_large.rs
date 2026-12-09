//! Read mode of a large document (A6b draft, stage 3a): one row for each line of the view, from
//! the windows of its owner, as plain text cut at the width of the column: no markdown, no wrap,
//! and no line numbers, which a change from outside can make wrong until a scan finds it (DOC-34).
//! A line that no window holds yet shows as loading; after a failure, the words of the failure.
use super::*;

/// The text of a row that waits for its read.
const LOADING: &str = "loading…";

/// Draws the read view of the large document that the note pane shows, in `col`: false when the
/// note pane shows no large document.
pub(crate) fn draw(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, col: Rect) -> bool {
    let Some(view) = app.docs.large_view() else { return false };
    let Some((rows, failed)) = app.docs.large().rows(usize::from(col.height)) else { return false };
    fr.regions.push((crate::text::select::Region::Note, col));
    let (width, active) = (usize::from(col.width), app.focus == Focus::Note && app.docs.writer().mode() != Mode::Write);
    let failed = failed.unwrap_or_default();
    let lines: Vec<Line> = rows.iter().enumerate().map(|(i, row)| {
        let line = row_line(row, failed, width, t);
        if active && view.top() + i == view.row() { tint(line, cursor_line(t), width) } else { line }
    }).collect();
    f.render_widget(Paragraph::new(lines), col);
    true
}

/// The line of the screen for `row`, at most `width` columns wide.
fn row_line(row: &crate::core::docs::large::Row<'_>, failed: &str, width: usize, t: &Theme) -> Line<'static> {
    use crate::core::docs::large::Row;
    match row {
        Row::Text(text) => Line::raw(cut(text, width)),
        Row::Cut(text) => Line::from(vec![Span::raw(cut(text, width.saturating_sub(1))), Span::styled("…", Style::new().fg(t.dim))]),
        Row::Loading => Line::styled(LOADING, Style::new().fg(t.dim)),
        Row::Failed => Line::styled(cut(failed, width), Style::new().fg(t.del)),
    }
}

/// The start of `text` that fills at most `width` columns, a tab as four spaces and another
/// control char as a space: the work is in the width of the screen, not of the line.
fn cut(text: &str, width: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let (shown, w) = match c {
            '\t' => ("    ", 4),
            c if c.is_control() => (" ", 1),
            c => ("", unicode_width::UnicodeWidthChar::width(c).unwrap_or(0)),
        };
        if used + w > width {
            break;
        }
        used += w;
        if shown.is_empty() { out.push(c) } else { out.push_str(shown) }
    }
    out
}
