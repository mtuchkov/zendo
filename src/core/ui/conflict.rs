//! The question of a backup that waits (WRITE-18 to WRITE-20): its words, the list of each change
//! of the backup that the file loses, which scrolls, and the two answers. It fits the screen: the
//! answers always show, and the list takes the rows that are left (S74-9).
use super::*;

/// The widest the question gets.
const WIDTH: u16 = 72;

/// The rows of the words of the question, `width` wide.
fn words(t: &Theme, width: u16, text: &str) -> Vec<Line<'static>> {
    markdown::wrap(vec![Span::styled(text.to_string(), Style::new().fg(t.fg))], width.saturating_sub(4) as usize, "  ", "  ")
}

/// The area of the question in the middle of `area`: as high as its words, its list and its
/// answers, at most the screen.
pub(super) fn conflict_rect(app: &App, t: &Theme, area: Rect) -> Rect {
    let w = WIDTH.min(area.width);
    let text = crate::core::app::conflict::question(app).1;
    let list = app.docs.conflicts().lost_rows().map_or(0, |rows| rows.len() + 1);
    let want = words(t, w, &text).len() + list + 4;
    super::layers::centered(area, w, (want as u16).min(area.height))
}

/// The question in the area `r`; the rects of the two answers.
pub(super) fn draw_conflict(f: &mut Frame, app: &App, t: &Theme, r: Rect) -> Option<(Rect, Rect)> {
    use crate::core::app::conflicts::Row;
    let (keep, text) = crate::core::app::conflict::question(app);
    let (yes, no) = super::overlays::answers(app, &keep, "keep the file");
    f.render_widget(Clear, r);
    let block = Block::bordered().title(" two versions ").border_style(Style::new().fg(t.ext.doc)).style(Style::new().bg(t.panel));
    let inner = block.inner(r);
    f.render_widget(block, r);
    let rows = app.docs.conflicts().lost_rows().unwrap_or_default();
    // The rows from the bottom: the answers and a blank row; the list takes what the words leave,
    // and at least a few rows.
    let room = inner.height.saturating_sub(2) as usize;
    let list_want = if rows.is_empty() { 0 } else { rows.len() + 1 };
    let mut lines = words(t, r.width, &text);
    lines.truncate(room.saturating_sub(list_want.min(5)));
    let window = room.saturating_sub(lines.len()).saturating_sub(1).min(rows.len());
    if window > 0 {
        lines.push(Line::raw(""));
        let start = app.docs.conflicts().lost_scroll().min(rows.len() - window);
        let width = inner.width.saturating_sub(4) as usize;
        let style = |row: Row| Style::new().fg(match row {
            Row::At => t.dim,
            Row::Lost => t.del,
            Row::File => t.add,
        });
        let shown = rows.iter().enumerate().skip(start).take(window);
        lines.extend(shown.map(|(i, (row, text))| {
            let below = rows.len() - start - window;
            let text = match () {
                _ if i + 1 == start + window && below > 0 => format!("↓ {below} more rows"),
                _ if i == start && start > 0 => format!("↑ {start} rows above"),
                _ => cut(text, width),
            };
            Line::from(vec![Span::raw("  "), Span::styled(text, style(*row))])
        }));
    }
    f.render_widget(Paragraph::new(lines), inner);
    let y = inner.bottom().saturating_sub(1);
    let x = inner.x + 2;
    f.render_widget(Paragraph::new(Line::from(vec![Span::styled(yes.clone(), Style::new().fg(t.ext.doc)), Span::raw("   "), Span::styled(no.clone(), Style::new().fg(t.dim))])), Rect { x, y, width: inner.width.saturating_sub(2), height: 1 });
    let button = |x: u16, s: &str| Rect { x, y, width: (s.width() as u16).min(inner.right().saturating_sub(x)), height: 1 };
    Some((button(x, &yes), button(x + yes.width() as u16 + 3, &no)))
}

/// `text` cut to `width` chars, with "…" at the cut.
fn cut(text: &str, width: usize) -> String {
    match text.char_indices().nth(width.saturating_sub(1)) {
        Some((at, _)) if text.chars().count() > width => format!("{}…", &text[..at]),
        _ => text.to_string(),
    }
}
