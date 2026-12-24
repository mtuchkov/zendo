//! The lines of a chat thread: messages, tool uses, proposals.
#[cfg(test)]
use super::thread_ink::{agent_inked, question_of, user_inked};
use super::{
    App, Cache, Focus, Frame, Line, Paragraph, Rect, Theme, blend, cursor_line, paint, tint_keep,
};
#[cfg(test)]
use crate::core::app::Item;
use crate::core::app::query;
use crate::core::app::{Shown, info};
#[cfg(test)]
use crate::core::docs::editor::Pass;

#[cfg(test)]
pub(in crate::core) use crate::core::agent::transcript::lay::{Blocks, MessageChips, PLAY};
use crate::core::app;
#[cfg(test)]
use crate::core::app::after;
#[cfg(test)]
use crate::core::shared::ink as themed;
use crate::text::decor::Decor;
#[cfg(test)]
use crate::text::ink;

/// The last `n` rows of the thread of the chat in the session view that waits, from the laid rows
/// of its model and the rows after its items, which the fit laid at the width of the view
/// (MODEL-7, HANDOFF-1); the draw fills their places at `now` (VIEW-8, KEYMAP-11), and paints their
/// code from the cache of the view `decor` (DOC-3).
pub(in crate::core) fn panel_tail(
    app: &App,
    t: &Theme,
    (now, decor): (app::At, &Decor),
    n: usize,
) -> Vec<Line<'static>> {
    let key = info::key(app);
    let rows = query::agent(app)
        .view()
        .tail(&key, query::agent(app).threads(), now)
        .keyed(&app.keys)
        .lit(decor);
    rows.window(rows.len().saturating_sub(n)..rows.len(), |row| row.line(t))
        .lines
}

/// The rows after the items as the view draws them, for a test: laid by the core at the width `w`,
/// in the colors of `t`, with their places filled at `now` and from the keymap.
#[cfg(test)]
fn after_lines(app: &App, rows: &[ink::Row], t: &Theme, now: app::At) -> Vec<Line<'static>> {
    Shown::lines(rows, Some(now))
        .keyed(&app.keys)
        .window(0..rows.len(), |row| row.line(t))
        .lines
}

/// The rows after the items of the thread of the chat, for a test.
#[cfg(test)]
pub(in crate::core) fn thread_after(
    app: &App,
    pass: Pass,
    t: &Theme,
    w: usize,
    now: app::At,
) -> Vec<Line<'static>> {
    after_lines(app, &after::thread_after(app, pass, w), t, now)
}

/// The rows after the items of the thread of the chat pane, for a test.
#[cfg(test)]
pub(in crate::core) fn transcript_after(
    app: &App,
    pass: Pass,
    t: &Theme,
    w: usize,
    now: app::At,
) -> Vec<Line<'static>> {
    after_lines(app, &after::transcript_after(app, pass, w), t, now)
}

/// A message of the agent with a play button on each shell block, and the rows of the blocks.
#[cfg(test)]
fn agent_blocks(s: &str, t: &Theme, w: usize) -> (Vec<Line<'static>>, Blocks) {
    let (rows, blocks) = agent_inked(s, w);
    (themed::lines(&rows, t), blocks)
}

/// A message of the user: a block of the selection color, with `›` in the accent color.
#[cfg(test)]
pub(in crate::core) fn user_lines(s: &str, t: &Theme, w: usize) -> Vec<Line<'static>> {
    user_lines_chips(s, t, w).0
}

/// The same, and the places of its chips: each `⟦…⟧` shows as a chip with a label from its text
/// (CLAUDE-62, CLAUDE-64).
#[cfg(test)]
fn user_lines_chips(s: &str, t: &Theme, w: usize) -> (Vec<Line<'static>>, MessageChips) {
    let (rows, chips) = user_inked(s, w);
    (themed::lines(&rows, t), chips)
}

/// The window of the thread from its row `start`, of the rows `rows`. While the transcript has
/// the keys, the view follows its cursor, and the cursor row and the selection show.
pub(super) fn draw_transcript(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    t: &Theme,
    body: Rect,
    (window, rows): (app::Rows, &Shown),
    (w, start): (usize, usize),
) {
    let h = body.height as usize;
    let on = query::agent(app).view().transcript().on() && query::focus(app) == Focus::Claude;
    let tr = query::agent(app).view().transcript();
    let (row, col) = tr.cursor();
    let sel = blend(t.bg, t.acc2, 0.42);
    let table = if on { tr.table(rows) } else { None };
    let view: Vec<Line> = (start..)
        .zip(window.lines)
        .map(|(i, l)| match tr.marked(table.as_ref(), i, rows) {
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
            (
                Rect {
                    x: body.x + (w as u16).saturating_sub(2),
                    y: body.y + (a - start) as u16,
                    width: 2,
                    height: 1,
                },
                c.clone(),
            )
        })
        .collect::<Vec<_>>();
    fr.play_buttons = play;
    if on && row >= start && row < start + h {
        let x: usize = tr
            .row_text(row, rows)
            .chars()
            .take(col)
            .map(|c| unicode_width::UnicodeWidthChar::width(c).unwrap_or(0))
            .sum();
        f.set_cursor_position((
            body.x + (x as u16).min(body.width.saturating_sub(1)),
            body.y + (row - start) as u16,
        ));
    }
}

#[cfg(test)]
#[path = "thread_probe_tests.rs"]
mod probe;

#[cfg(test)]
#[path = "thread_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "thread_count_tests.rs"]
mod count_tests;

#[cfg(test)]
#[path = "thread_ink_tests.rs"]
mod ink_tests;

#[cfg(test)]
#[path = "thread_model_tests.rs"]
mod model_tests;
