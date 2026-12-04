//! The lines of a chat thread: messages, tool uses, proposals.
use super::*;
use super::thread_chips::with_labels;
use super::thread_ink::{ItemInks, item_inked};
use super::thread_ink::question_of;
use crate::core::transcript::lay::guess_rows;
#[cfg(test)]
use super::thread_ink::{agent_inked, user_inked};
use crate::core::app::{ItemRows, Part, Shown};

#[cfg(test)]
pub(crate) use crate::core::transcript::lay::{Blocks, MessageChips, PLAY};

/// The rows of the thread of the chat at the width `w`: the rows of its items from the cache of the
/// view, shared and not copied, then the status of the turn, the queue and the state of the Claude
/// Code session.
#[cfg(test)]
pub(crate) fn panel_lines(app: &App, pass: Pass, t: &Theme, w: usize, now: crate::core::app::At) -> Shown {
    panel_rows(app, pass, t, w, now, false)
}

/// The same; `quiet`: the model holds the sums of these rows, and the draw changes none (VIEW-1).
pub(crate) fn panel_rows(app: &App, pass: Pass, t: &Theme, w: usize, now: crate::core::app::At, quiet: bool) -> Shown {
    let shown = with_items(app, t, w, (now, quiet), |th, rows| rows.shown(after_items(app, th, t, w, now)));
    shown.unwrap_or_else(|| Shown::from_lines(no_items(app, pass, t, w, now)))
}

/// The last `n` rows of the thread of the chat at the width `w`, as `panel_lines` ends.
pub(crate) fn panel_tail(app: &App, pass: Pass, t: &Theme, w: usize, now: crate::core::app::At, n: usize) -> Vec<Line<'static>> {
    // The rows of the chat that the model holds stay: the tail then gets sums of its own.
    let quiet = app.agent.view().shares_rows();
    let shown = panel_rows(app, pass, t, w, now, quiet);
    let shown = if quiet { shown.frozen() } else { shown };
    // The items of the tail get the counts of their render: a guess of one of them moves the rows.
    for _ in 0..3 {
        if !shown.settle(shown.len().saturating_sub(n)..shown.len()) {
            break;
        }
    }
    shown.window(shown.len().saturating_sub(n)..shown.len()).lines
}

/// `read` of the thread of the chat and the rows of its items; none while it has no item and no
/// turn.
fn with_items<R>(app: &App, t: &Theme, w: usize, (now, quiet): (crate::core::app::At, bool), read: impl FnOnce(&crate::core::app::Thread, super::thread_rows::ThreadRows) -> R) -> Option<R> {
    let key = crate::core::app::info::key(app);
    let th = app.agent.threads().get(&key).filter(|th| !th.items.is_empty() || th.busy.is_some())?;
    let of = super::thread_rows::Of { app: crate::core::app::info::identity(app), thread: &key, width: w, theme: t, now, quiet };
    Some(super::thread_rows::with_rows(&of, &th.items, |it, at_once| item_rows(it, t, w, now, at_once), |rows| read(th, rows)))
}

/// What the chat says with no item: what it does, and the state of the Claude Code session.
fn no_items(app: &App, pass: Pass, t: &Theme, w: usize, now: crate::core::app::At) -> Vec<Line<'static>> {
    let mut out = empty_thread(app, &crate::core::app::info::scope(app, pass), Style::new().fg(t.dim), w);
    out.extend(cli_line(app, t, now));
    out
}

/// The rows of one item, which render again after the limit of memory took them. The item renders at once when `now` (the last item, which the stream changes: once).
/// Each other item gets a guess of its rows: a draw counts a budget of items, and a window counts
/// its own, so no draw counts or renders all items (VIEW-4, VIEW-6, BUDGET-1). A message of the
/// agent is counted with no render. The item is shared with the model: no copy of its text.
fn item_rows(it: &std::rc::Rc<Item>, t: &Theme, w: usize, at: crate::core::app::At, now: bool) -> Part {
    let (t, src, took) = (*t, it.clone(), ran(it, at));
    let make = move || plain_rows(&src, took, &t, w);
    if now {
        return Part::made(make);
    }
    let (size, guess) = guess_rows(it, w);
    let Item::Agent(_) = &**it else { return Part::lazy(size, guess, None, make) };
    let text = it.clone();
    let counter = move || crate::core::transcript::lay::count_rows(&text, w).unwrap_or(0);
    Part::lazy(size, guess, Some(Box::new(counter)), make)
}

/// The time that a run of tools took, or runs until `now`; zero for the other items.
fn ran(it: &Item, now: crate::core::app::At) -> std::time::Duration {
    let Item::Tools { started, took, .. } = it else { return std::time::Duration::ZERO };
    took.unwrap_or_else(|| now.since(*started))
}

impl ItemInks {
    /// The rows in the colors of the theme `t`; a run of tools shows the time `took`.
    pub(crate) fn themed(self, took: std::time::Duration, t: &Theme) -> ItemRows {
        let time = super::steps::shown_time(took);
        let lines = self.rows.into_iter().map(|row| row.with_clock(&time).line(t)).collect();
        ItemRows { lines, blocks: self.blocks, steps: self.steps, chips: self.chips }
    }
}

/// The rows of an item in the colors of the theme `t`: its layout, which reads no theme
/// (MODEL-7), styled; a run of tools shows the time `took`.
fn plain_rows(it: &Item, took: std::time::Duration, t: &Theme, w: usize) -> ItemRows {
    item_inked(it, w).themed(took, t)
}

/// The rows after the items: the status of the turn, the queue, the state of the Claude Code
/// session.
fn after_items(app: &App, th: &crate::core::app::Thread, t: &Theme, w: usize, now: crate::core::app::At) -> Vec<Line<'static>> {
    let dim = Style::new().fg(t.dim);
    let mut out: Vec<Line<'static>> = th.busy.map(|start| Line::styled(super::steps::status_line(th, start, now), dim)).into_iter().collect();
    for q in &th.queue {
        out.extend(markdown::wrap(vec![Span::styled(format!("queued › {}", with_labels(question_of(&q.question))), dim)], w, "", "         "));
    }
    out.extend(cli_line(app, t, now));
    out
}

/// A message of the agent with a play button on each shell block, and the rows of the blocks.
#[cfg(test)]
fn agent_blocks(s: &str, t: &Theme, w: usize) -> (Vec<Line<'static>>, Blocks) {
    let (rows, blocks) = agent_inked(s, w);
    (super::ink::lines(&rows, t), blocks)
}

/// The state of the Claude Code session of the agent session in the chat (SESSIONS-20).
fn cli_line(app: &App, t: &Theme, now: crate::core::app::At) -> Option<Line<'static>> {
    use crate::session::State;
    let state = app.agent.cli().state(app.state.session.min(crate::core::app::SESSIONS - 1))?;
    let shows = app.keys.key(crate::keys::Pane::Chat, "handoff").map(|k| format!(" · {k} shows it")).unwrap_or_default();
    let spin = SPIN[(app.agent.cli().since(now.instant).as_millis() / 300) as usize % 4];
    let cli = crate::core::app::info::names(app).cli;
    let (text, color) = match state {
        State::Works => (format!("{cli} works {spin}"), t.dim),
        State::Waits => (format!("{cli} waits for you"), t.acc),
        State::Idle => (format!("{cli} is idle"), t.dim),
    };
    Some(Line::from(vec![Span::styled(text, Style::new().fg(color)), Span::styled(shows, Style::new().fg(t.dim))]))
}

/// A message of the user: a block of the selection color, with `›` in the accent color.
#[cfg(test)]
pub(crate) fn user_lines(s: &str, t: &Theme, w: usize) -> Vec<Line<'static>> {
    user_lines_chips(s, t, w).0
}

/// The same, and the places of its chips: each `⟦…⟧` shows as a chip with a label from its text
/// (CLAUDE-62, CLAUDE-64).
#[cfg(test)]
fn user_lines_chips(s: &str, t: &Theme, w: usize) -> (Vec<Line<'static>>, MessageChips) {
    let (rows, chips) = user_inked(s, w);
    (super::ink::lines(&rows, t), chips)
}

/// A message of the agent: markdown on the panel. Inline code and code blocks take the color of
/// the note, so they stand out from the panel.
#[cfg(test)]
pub(crate) fn agent_lines(s: &str, t: &Theme, w: usize) -> Vec<Line<'static>> {
    let on_panel = Theme { panel: t.bg, ..*t };
    markdown::render(&markdown::plain(s.trim_end()), w, &on_panel, false).lines
}

/// What the chat says before the first question.
fn empty_thread(app: &App, key: &str, dim: Style, w: usize) -> Vec<Line<'static>> {
    let word = crate::core::app::info::file_word(app);
    let what = if key == ALL_KEY { "all notes".to_string() } else { format!("this {word}") };
    let who = crate::core::app::info::profile(app).map_or("The agent", |p| p.name);
    let reads = if key == ALL_KEY { "the notes".to_string() } else { format!("the {word} and the notes it links to") };
    let mut out = Vec::new();
    for s in [
        format!("Ask about {what}."),
        String::new(),
        format!("{who} reads {reads}, and edits files without a question."),
        String::new(),
        "Shell commands are blocked.".to_string(),
    ] {
        out.extend(markdown::wrap(vec![Span::styled(s, dim)], w, "", ""));
    }
    out
}

/// The window of the thread from its row `start`. While the transcript has the keys, the view
/// follows its cursor, and the cursor row and the selection show.
pub(super) fn draw_transcript(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, body: Rect, window: crate::core::app::Rows, (w, start): (usize, usize)) {
    let h = body.height as usize;
    let on = app.agent.view().transcript().on() && app.focus == Focus::Claude;
    let tr = app.agent.view().transcript();
    let (row, col) = tr.cursor();
    let sel = delta::mix(t.bg, t.acc2, 0.42);
    let table = if on { tr.table() } else { None };
    let view: Vec<Line> = (start..)
        .zip(window.lines)
        .map(|(i, l)| match tr.marked(table.as_ref(), i) {
            Some((a, b)) if on => paint(l, a, b, sel),
            _ if on && i == row => tint_keep(l, cursor_line(t), w),
            _ => l,
        })
        .collect();
    f.render_widget(Paragraph::new(view), body);
    let play = window.blocks.iter().map(|(a, _, c)| (Rect { x: body.x + (w as u16).saturating_sub(2), y: body.y + (a - start) as u16, width: 2, height: 1 }, c.clone())).collect::<Vec<_>>();
    fr.play_buttons = play;
    if on && row >= start && row < start + h {
        let x: usize = tr.row_text(row).chars().take(col).map(|c| unicode_width::UnicodeWidthChar::width(c).unwrap_or(0)).sum();
        f.set_cursor_position((body.x + (x as u16).min(body.width.saturating_sub(1)), body.y + (row - start) as u16));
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
