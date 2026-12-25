//! The draw of the view of the chat pane (VIEW-1, MODEL-7, LAYOUT-3): `update` laid the rows of the
//! window in the model of the thread, froze them while the transcript has the keys, and fitted its
//! scroll; the draw takes the same rows and the same first row, colors the rows of the screen, and
//! changes nothing. The session view that waits draws the end of the thread (HANDOFF-1).
use super::{ChatView, Threads};
use crate::core::shared::paint::{ChatLook, cursor_line, paint, tint_keep};
use crate::core::shared::theme::blend;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

/// What a draw of the transcript gives the cache of the frame: the chips of the messages of the
/// window (their row, first column, width and text), the first row of the window, the play
/// buttons of the shell blocks, and the count of the rows that wait below frozen rows (PANES-53).
pub type Drawn = (
    Vec<(usize, u16, u16, String)>,
    usize,
    Vec<(Rect, String)>,
    usize,
);

impl ChatView {
    /// The window of the thread `key` in `body`, `w` wide: the frozen rows while `hold`, else the
    /// laid rows. While the transcript has the keys and the chat the focus (`focused`), the view
    /// follows its cursor, and the cursor row and the selection show.
    pub fn draw(
        &self,
        f: &mut Frame,
        (body, w): (Rect, usize),
        (threads, key, hold, focused): (&Threads, &str, bool, bool),
        look: ChatLook,
    ) -> Drawn {
        let (t, now) = (look.theme, look.now);
        let h = body.height as usize;
        let (rows, new) = self.drawn((key, w), hold, threads, now);
        let rows = rows.lit(look.decor);
        let start = self.start_rows(&rows, h, hold).min(rows.len());
        let window = rows.window(start..start + h, |row| row.line(t));
        let on = self.transcript.on() && focused;
        let tr = &self.transcript;
        let (row, col) = tr.cursor();
        let sel = blend(t.bg, t.acc2, 0.42);
        let table = if on { tr.table(&rows) } else { None };
        let view: Vec<Line> = (start..)
            .zip(window.lines)
            .map(|(i, l)| match tr.marked(table.as_ref(), i, &rows) {
                Some((a, b)) if on => paint(l, a, b, sel),
                _ if on && i == row => tint_keep(l, cursor_line(t), w),
                _ => l,
            })
            .collect();
        f.render_widget(Paragraph::new(view), body);
        let play = window
            .blocks
            .iter()
            .map(|(a, _, c)| {
                let at = Rect {
                    x: body.x + (w as u16).saturating_sub(2),
                    y: body.y + (a - start) as u16,
                    width: 2,
                    height: 1,
                };
                (at, c.clone())
            })
            .collect();
        if on && row >= start && row < start + h {
            let x: usize = tr
                .row_text(row, &rows)
                .chars()
                .take(col)
                .map(|c| unicode_width::UnicodeWidthChar::width(c).unwrap_or(0))
                .sum();
            f.set_cursor_position((
                body.x + (x as u16).min(body.width.saturating_sub(1)),
                body.y + (row - start) as u16,
            ));
        }
        (window.chips, start, play, new)
    }

    /// The last `n` rows of the thread `key` in the session view that waits, from the laid rows of
    /// its model and the rows after its items, which the fit laid at the width of the view
    /// (MODEL-7, HANDOFF-1); their places are filled at the time of the draw (VIEW-8),
    /// with the names of their keys at the fit (KEYMAP-11), and their code is painted from the cache of the view (DOC-3).
    pub fn tail_lines(
        &self,
        (threads, key, n): (&Threads, &str, usize),
        look: ChatLook,
    ) -> Vec<Line<'static>> {
        let rows = self.tail(key, threads, look.now).lit(look.decor);
        rows.window(rows.len().saturating_sub(n)..rows.len(), |row| {
            row.line(look.theme)
        })
        .lines
    }
}
