//! The lines of a chat thread: messages, tool uses, proposals.
use super::*;
use super::thread_chips::with_labels;
use super::thread_ink::question_of;
#[cfg(test)]
use super::thread_ink::{agent_inked, user_inked};
use crate::core::app::Shown;

#[cfg(test)]
pub(crate) use crate::core::transcript::lay::{Blocks, MessageChips, PLAY};

/// The rows after the items of the thread of the chat at the width `w`: the status of the turn,
/// the queue and the state of the Claude Code session; with no item and no turn, what the chat
/// does.
pub(crate) fn thread_after(app: &App, pass: Pass, t: &Theme, w: usize, now: crate::core::app::At) -> Vec<Line<'static>> {
    let key = crate::core::app::info::key(app);
    match app.agent.threads().get(&key).filter(|th| !th.items.is_empty() || th.busy.is_some()) {
        Some(th) => after_items(app, th, t, w, now),
        None => no_items(app, pass, t, w, now),
    }
}

/// The last `n` rows of the thread of the chat at the width `w`, from the laid rows of its model,
/// which the fit of the session view laid at that width (MODEL-7).
pub(crate) fn panel_tail(app: &App, pass: Pass, t: &Theme, w: usize, now: crate::core::app::At, n: usize) -> Vec<Line<'static>> {
    let after = thread_after(app, pass, t, w, now);
    let key = crate::core::app::info::key(app);
    let rows = match app.agent.threads().get(&key).filter(|th| !th.items.is_empty() || th.busy.is_some()) {
        Some(th) => Shown::new(th.laid(), &th.items, &after, Some(now)),
        None => Shown::lines(&after),
    };
    rows.window(rows.len().saturating_sub(n)..rows.len(), |row| row.line(t)).lines
}

/// What the chat says with no item: what it does, and the state of the Claude Code session.
fn no_items(app: &App, pass: Pass, t: &Theme, w: usize, now: crate::core::app::At) -> Vec<Line<'static>> {
    let mut out = empty_thread(app, &crate::core::app::info::scope(app, pass), Style::new().fg(t.dim), w);
    out.extend(cli_line(app, t, now));
    out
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

/// The window of the thread from its row `start`, of the rows `rows`. While the transcript has
/// the keys, the view follows its cursor, and the cursor row and the selection show.
pub(super) fn draw_transcript(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, body: Rect, (window, rows): (crate::core::app::Rows, &Shown), (w, start): (usize, usize)) {
    let h = body.height as usize;
    let on = app.agent.view().transcript().on() && app.focus == Focus::Claude;
    let tr = app.agent.view().transcript();
    let (row, col) = tr.cursor();
    let sel = delta::mix(t.bg, t.acc2, 0.42);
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
    let play = window.blocks.iter().map(|(a, _, c)| (Rect { x: body.x + (w as u16).saturating_sub(2), y: body.y + (a - start) as u16, width: 2, height: 1 }, c.clone())).collect::<Vec<_>>();
    fr.play_buttons = play;
    if on && row >= start && row < start + h {
        let x: usize = tr.row_text(row, rows).chars().take(col).map(|c| unicode_width::UnicodeWidthChar::width(c).unwrap_or(0)).sum();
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
