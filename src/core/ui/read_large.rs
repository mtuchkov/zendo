//! Read mode of a large document (A6b draft, stage 3a): one row for each line of the view, from
//! the windows of its owner, as plain text cut at the width of the column: no markdown, no wrap,
//! and no line numbers, which a change from outside can make wrong until a scan finds it (DOC-34).
//! A line that no window holds yet shows as loading; after a failure, the words of the failure.
//! In write mode (DOC-32) the rows are the lines of the edited text, and the line of the cursor
//! shows the cursor, its start scrolled so that the cursor fits; no row has a line number.
use super::{
    App, Cache, Focus, Frame, Line, Mode, Paragraph, Rect, Span, Style, Theme, cursor_line,
    tint_keep,
};
use crate::core::app::query;
use crate::core::shared::large_draw::Row;
use crate::text::select::Region;

/// The text of a row that waits for its read.
const LOADING: &str = "loading…";

/// Draws the read view of the large document that the note pane shows, in `col`: false when the
/// note pane shows no large document.
pub(crate) fn draw(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, col: Rect) -> bool {
    let width = usize::from(col.width);
    let Some(draw) = query::docs(app).large_draw(usize::from(col.height), width) else {
        return false;
    };
    fr.regions.push((Region::Note, col));
    let active =
        query::focus(app) == Focus::Note && query::docs(app).writer().mode() != Mode::Write;
    let (rows, failed) = (&draw.rows, draw.failed.as_str());
    let writing = draw.caret.filter(|_| query::focus(app) == Focus::Note);
    let lines: Vec<Line> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let on_row = draw.cursor == Some(i);
            let line = match (row, writing) {
                (Row::Text(_), Some(col)) if on_row => caret_line(&draw.around, col, width, t),
                _ => row_line(row, failed, width, t),
            };
            if (active || writing.is_some()) && on_row {
                on_cursor(line, width, t)
            } else {
                line
            }
        })
        .collect();
    f.render_widget(Paragraph::new(lines), col);
    true
}

/// The line of the cursor on the colour of the cursor line, `width` columns wide; the caret of
/// write mode keeps its own colours.
fn on_cursor(line: Line<'static>, width: usize, t: &Theme) -> Line<'static> {
    tint_keep(line, cursor_line(t), width)
}

/// The line of the screen for `row`, at most `width` columns wide.
fn row_line(row: &Row, failed: &str, width: usize, t: &Theme) -> Line<'static> {
    match row {
        Row::Text(text) => Line::raw(cut(text, width)),
        Row::Cut(text) => Line::from(vec![
            Span::raw(cut(text, width.saturating_sub(1))),
            Span::styled("…", Style::new().fg(t.dim)),
        ]),
        Row::Loading => Line::styled(LOADING, Style::new().fg(t.dim)),
        Row::Failed => Line::styled(cut(failed, width), Style::new().fg(t.del)),
    }
}

/// The line of the cursor in write mode: from the first char that lets the char `col` show, with
/// that char in reverse; the work is in the length of the line that shows.
fn caret_line(text: &str, col: usize, width: usize, t: &Theme) -> Line<'static> {
    let chars: Vec<char> = text.chars().collect();
    let col = col.min(chars.len());
    // The char that the caret shows: a char that fills one column or more, and fits in the line;
    // past the end of the line, on a control char, on a mark of no column and on a char wider than
    // the line, the caret is a space.
    let under = chars
        .get(col)
        .copied()
        .filter(|c| !c.is_control() && (1..=width.max(1)).contains(&columns(*c)));
    let caret = under.map_or(1, columns);
    let mut used: usize = chars[..col].iter().copied().map(columns).sum();
    let mut left = 0;
    while used + caret > width.max(1) && left < col {
        used -= columns(chars[left]);
        left += 1;
    }
    let at = under.map_or_else(|| " ".to_string(), String::from);
    let before: String = chars[left..col].iter().collect();
    let after: String = chars.get(col + 1..).unwrap_or_default().iter().collect();
    let rest = width.saturating_sub(used + caret);
    Line::from(vec![
        Span::raw(cut(&before, used)),
        Span::styled(at, Style::new().fg(t.bg).bg(t.fg)),
        Span::raw(cut(&after, rest)),
    ])
}

/// The start of `text` that fills at most `width` columns, a tab as four spaces and another
/// control char as a space: the work is in the width of the screen, not of the line.
fn cut(text: &str, width: usize) -> String {
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = columns(c);
        if used + w > width {
            break;
        }
        used += w;
        match c {
            '\t' => out.push_str("    "),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// The columns of a char as the view draws it: a tab four, another control char one (a space),
/// and any other char its width; `cut` and `caret_line` count by it alike.
fn columns(c: char) -> usize {
    match c {
        '\t' => 4,
        c if c.is_control() => 1,
        c => unicode_width::UnicodeWidthChar::width(c).unwrap_or(0),
    }
}

#[cfg(test)]
#[path = "read_large_tests.rs"]
mod tests;
