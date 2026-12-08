//! The question of a backup that waits (WRITE-18 to WRITE-20): its words, the list of each change
//! of the backup that the file loses, which scrolls, and the two answers. It fits the screen: the
//! answers always show, and the list takes the rows that are left (S74-9).
use super::*;
use crate::core::app::conflicts::Row;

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

/// The rows of the words that show and the rows of the list, in a question whose inside is
/// `height` rows high, with `words` rows of words and `n` rows of the list (S77-5): the answers
/// and a blank row before them stay; the words get their rows first, and the list, after a blank
/// row, gets the rows that are left, at least one.
fn split(words: usize, height: usize, n: usize) -> (usize, usize) {
    let room = height.saturating_sub(2);
    if n == 0 {
        return (words.min(room), 0);
    }
    let kept = words.min(room.saturating_sub(2));
    (kept, room.saturating_sub(kept + 1).min(n))
}

/// The rows of the list of the question on the screen as it is now, for the keys that move it
/// (S77-1, S77-3).
pub(crate) fn conflict_list_room(app: &App) -> usize {
    let t = *crate::core::app::info::theme(app);
    let r = conflict_rect(app, &t, Rect::new(0, 0, app.screen.width, app.screen.height));
    let n = app.docs.conflicts().lost_rows().map_or(0, |rows| rows.len());
    let text = crate::core::app::conflict::question(app).1;
    split(words(&t, r.width, &text).len(), r.height.saturating_sub(2) as usize, n).1
}

/// The question in the area `r`; the rects of the two answers.
pub(super) fn draw_conflict(f: &mut Frame, app: &App, t: &Theme, r: Rect) -> Option<(Rect, Rect)> {
    let (keep, text) = crate::core::app::conflict::question(app);
    let (yes, no) = super::overlays::answers(app, &keep, "keep the file");
    f.render_widget(Clear, r);
    let block = Block::bordered().title(" two versions ").border_style(Style::new().fg(t.ext.doc)).style(Style::new().bg(t.panel));
    let inner = block.inner(r);
    f.render_widget(block, r);
    let rows = app.docs.conflicts().lost_rows().unwrap_or_default();
    let mut lines = words(t, r.width, &text);
    let (kept, room) = split(lines.len(), inner.height as usize, rows.len());
    lines.truncate(kept);
    if room > 0 {
        lines.push(Line::raw(""));
        lines.extend(list(t, &rows, room, app.docs.conflicts().lost_scroll(), inner.width.saturating_sub(4) as usize));
    }
    f.render_widget(Paragraph::new(lines), inner);
    let y = inner.bottom().saturating_sub(1);
    let x = inner.x + 2;
    f.render_widget(Paragraph::new(Line::from(vec![Span::styled(yes.clone(), Style::new().fg(t.ext.doc)), Span::raw("   "), Span::styled(no.clone(), Style::new().fg(t.dim))])), Rect { x, y, width: inner.width.saturating_sub(2), height: 1 });
    let button = |x: u16, s: &str| Rect { x, y, width: (s.width() as u16).min(inner.right().saturating_sub(x)), height: 1 };
    Some((button(x, &yes), button(x + yes.width() as u16 + 3, &no)))
}

/// The rows of the list that show in `room` rows from `scroll`, each cut to `width` cells, with
/// the rows of more that count the rows that do not show (S77-2).
fn list(t: &Theme, rows: &[(Row, String)], room: usize, scroll: usize, width: usize) -> Vec<Line<'static>> {
    let w = crate::core::app::conflicts::window(rows.len(), room, scroll);
    let style = |row: Row| Style::new().fg(match row {
        Row::At => t.dim,
        Row::Lost => t.del,
        Row::File => t.add,
    });
    let line = |text: String, style: Style| Line::from(vec![Span::raw("  "), Span::styled(text, style)]);
    let more = |n: usize, before: &str, after: &str| line(format!("{before} {n} {} {after}", if n == 1 { "row" } else { "rows" }).trim_end().to_string(), Style::new().fg(t.dim));
    let above = w.above.then(|| more(w.start, "↑", "above"));
    let below = w.below.then(|| more(rows.len() - w.start - w.len, "↓", "more"));
    let shown = rows[w.start..w.start + w.len].iter().map(|(row, text)| line(cut(text, width), style(*row)));
    above.into_iter().chain(shown).chain(below).collect()
}

/// `text` cut to `width` cells, with "…" at the cut (S77-4).
fn cut(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_string();
    }
    let mut used = 0;
    let kept: String = text.chars().take_while(|c| {
        used += unicode_width::UnicodeWidthChar::width(*c).unwrap_or(0);
        used < width
    }).collect();
    format!("{kept}…")
}
