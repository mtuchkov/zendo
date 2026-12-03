//! The lines of a chat thread: messages, tool uses, proposals.
use super::*;
use super::thread_chips::{chip_places, message_spans, with_labels};

pub(crate) fn kind_verb(kind: &str) -> &str {
    match kind {
        "read" => "read",
        "edit" => "edit",
        "search" => "search",
        "fetch" => "fetch",
        "execute" => "shell",
        "think" => "think",
        "delete" => "delete",
        "move" => "move",
        _ => "tool",
    }
}

/// The shell blocks of a thread: their first row, the row after them, their command.
pub(crate) type Blocks = Vec<(usize, usize, String)>;
/// The chips of the messages of the user: the row, the first column, the width, and the text in
/// the marks of the chip (CLAUDE-63).
pub(crate) type MessageChips = Vec<(usize, u16, u16, String)>;

/// The rows of the thread of the chat at the width `w`: the rows of its items from the cache of the
/// view, then the status of the turn, the queue and the state of the Claude Code session.
pub(crate) fn panel_lines(app: &App, t: &Theme, w: usize, now: crate::core::app::At) -> crate::core::app::Rows {
    let mut out = crate::core::app::Rows::default();
    let after = with_items(app, t, w, now, |th, rows| {
        rows.append_all(&mut out);
        after_items(app, th, t, w, now)
    });
    out.lines.extend(after.unwrap_or_else(|| no_items(app, t, w, now)));
    out
}

/// The last `n` rows of the thread of the chat at the width `w`, as `panel_lines` ends.
pub(crate) fn panel_tail(app: &App, t: &Theme, w: usize, now: crate::core::app::At, n: usize) -> Vec<Line<'static>> {
    let lines = with_items(app, t, w, now, |th, rows| {
        let after = after_items(app, th, t, w, now);
        let mut lines = rows.tail(n.saturating_sub(after.len()));
        lines.extend(after);
        lines
    });
    let lines = lines.unwrap_or_else(|| no_items(app, t, w, now));
    lines[lines.len().saturating_sub(n)..].to_vec()
}

/// `read` of the thread of the chat and the rows of its items; none while it has no item and no
/// turn.
fn with_items<R>(app: &App, t: &Theme, w: usize, now: crate::core::app::At, read: impl FnOnce(&crate::core::app::Thread, super::thread_rows::ThreadRows) -> R) -> Option<R> {
    let key = crate::core::app::info::key(app);
    let th = app.agent.threads.get(&key).filter(|th| !th.items.is_empty() || th.busy.is_some())?;
    let details = app.agent.view.details();
    let of = super::thread_rows::Of { app: app.identity, thread: &key, width: w, theme: t, details, now };
    Some(super::thread_rows::with_rows(&of, &th.items, |it| item_rows(it, t, w, details, now), |rows| read(th, rows)))
}

/// What the chat says with no item: what it does, and the state of the Claude Code session.
fn no_items(app: &App, t: &Theme, w: usize, now: crate::core::app::At) -> Vec<Line<'static>> {
    let mut out = empty_thread(app, &crate::core::app::info::scope(app), Style::new().fg(t.dim), w);
    out.extend(cli_line(app, t, now));
    out
}

/// The rows of one item. A message keeps its rows in the cache of the view under the stamp of its
/// last change, so the transcript renders it once for `update` and for the draw (VIEW-6).
fn item_rows(it: &Item, t: &Theme, w: usize, details: bool, now: crate::core::app::At) -> super::thread_rows::ItemRows {
    let dim = Style::new().fg(t.dim);
    let lines = |lines| super::thread_rows::ItemRows { lines, ..Default::default() };
    match it {
        Item::User(s) => {
            let (lines, chips) = user_lines_chips(question_of(s), t, w);
            super::thread_rows::ItemRows { lines, chips, ..Default::default() }
        }
        Item::Agent(s) => {
            let (lines, blocks) = agent_blocks(s, t, w);
            super::thread_rows::ItemRows { lines, blocks, ..Default::default() }
        }
        Item::Tools { uses, started, took } => {
            let (lines, steps) = super::steps::tool_lines(details, uses, took.unwrap_or_else(|| now.since(*started)), dim, w);
            super::thread_rows::ItemRows { lines, steps, ..Default::default() }
        }
        Item::Blocked(s) => lines(markdown::wrap(vec![Span::styled(format!("blocked a shell command: {s}"), dim)], w, "", "")),
        Item::Info(s) => lines(vec![Line::styled(s.clone(), dim.add_modifier(Modifier::ITALIC))]),
        Item::Error(s) => lines(markdown::wrap(vec![Span::styled(s.clone(), Style::new().fg(t.del))], w, "", "")),
        Item::Question(a) => lines(super::questions::lines(a, t, w)),
    }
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

/// The play button of a shell block: green, at the right end of its first row (TERM-8).
pub(crate) const PLAY: &str = "▶";

/// The play button at the right end of `l`: the padding of a code block gives way to it.
fn put_play(l: &mut Line<'static>, t: &Theme, w: usize) {
    let used = |l: &Line| l.spans.iter().map(|s| s.content.width()).sum::<usize>();
    while used(l) + 2 > w {
        let Some(last) = l.spans.last_mut() else { break };
        let text = last.content.to_string();
        let Some(cut) = text.strip_suffix(' ') else { break };
        last.content = cut.to_string().into();
    }
    let pad = w.saturating_sub(used(l) + 2);
    l.spans.push(Span::styled(" ".repeat(pad), l.spans.last().map(|s| s.style).unwrap_or_default()));
    l.spans.push(Span::styled(PLAY, Style::new().fg(t.add).add_modifier(Modifier::BOLD)));
}

/// A message of the agent with a play button on each shell block, and the rows of the blocks.
fn agent_blocks(s: &str, t: &Theme, w: usize) -> (Vec<Line<'static>>, Blocks) {
    let on_panel = Theme { panel: t.bg, ..*t };
    let src = s.trim_end();
    let r = markdown::render(&markdown::plain(src), w, &on_panel, false);
    let mut lines = r.lines;
    let n = lines.len();
    let row = |i: usize| r.rows.get(i).copied().unwrap_or(n);
    let mut blocks = Blocks::new();
    for b in crate::text::shell::blocks(src) {
        let (first, end) = (row(b.fence), row(b.close).max(row(b.fence) + 1));
        if let Some(l) = lines.get_mut(first) {
            put_play(l, t, w);
        }
        blocks.push((first, end.min(n), b.command));
    }
    (lines, blocks)
}

/// The state of the Claude Code session of the agent session in the chat (SESSIONS-20).
fn cli_line(app: &App, t: &Theme, now: crate::core::app::At) -> Option<Line<'static>> {
    use crate::session::State;
    let state = app.agent.cli.state(app.state.session.min(crate::core::app::SESSIONS - 1))?;
    let shows = app.keys.key(crate::keys::Pane::Chat, "handoff").map(|k| format!(" · {k} shows it")).unwrap_or_default();
    let spin = SPIN[(app.agent.cli.since(now.instant).as_millis() / 300) as usize % 4];
    let cli = crate::core::app::info::names(app).cli;
    let (text, color) = match state {
        State::Works => (format!("{cli} works {spin}"), t.dim),
        State::Waits => (format!("{cli} waits for you"), t.acc),
        State::Idle => (format!("{cli} is idle"), t.dim),
    };
    Some(Line::from(vec![Span::styled(text, Style::new().fg(color)), Span::styled(shows, Style::new().fg(t.dim))]))
}

/// The question in a message that zendo sent: a replayed message has the context before it.
fn question_of(s: &str) -> &str {
    s.rsplit_once("\nQuestion: ").map(|(_, q)| q).or_else(|| s.strip_prefix("Question: ")).unwrap_or(s)
}

/// A message of the user: a block of the selection color, with `›` in the accent color.
pub fn user_lines(s: &str, t: &Theme, w: usize) -> Vec<Line<'static>> {
    user_lines_chips(s, t, w).0
}

/// The same, and the places of its chips: each `⟦…⟧` shows as a chip with a label from its text
/// (CLAUDE-62, CLAUDE-64).
fn user_lines_chips(s: &str, t: &Theme, w: usize) -> (Vec<Line<'static>>, MessageChips) {
    let (spans, contents) = message_spans(s, Style::new().fg(t.fg), chip_styles(t));
    let mut lines = markdown::wrap(spans, w.saturating_sub(1), " › ", "   ");
    if let Some(first) = lines.first_mut().and_then(|l| l.spans.first_mut()) {
        first.style = Style::new().fg(t.acc).add_modifier(Modifier::BOLD);
    }
    let lines: Vec<Line<'static>> = lines.into_iter().map(|l| tint_keep(l, t.sel, w)).collect();
    let places = chip_places(&lines, t, &contents);
    (lines, places)
}

/// A message of the agent: markdown on the panel. Inline code and code blocks take the color of
/// the note, so they stand out from the panel.
pub fn agent_lines(s: &str, t: &Theme, w: usize) -> Vec<Line<'static>> {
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

/// The thread, from the bottom up. While the transcript has the keys, the view follows its cursor,
/// and the cursor row and the selection show.
pub(super) fn draw_transcript(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, body: Rect, lines: Vec<Line<'static>>, (w, start): (usize, usize)) {
    let h = body.height as usize;
    let on = app.agent.view.transcript().on() && app.focus == Focus::Claude;
    let tr = app.agent.view.transcript();
    let (row, col) = tr.cursor();
    let sel = delta::mix(t.bg, t.acc2, 0.42);
    let table = if on { tr.table() } else { None };
    let view: Vec<Line> = lines
        .into_iter()
        .enumerate()
        .skip(start)
        .take(h)
        .map(|(i, l)| match tr.marked(table.as_ref(), i) {
            Some((a, b)) if on => paint(l, a, b, sel),
            _ if on && i == row => tint_keep(l, cursor_line(t), w),
            _ => l,
        })
        .collect();
    f.render_widget(Paragraph::new(view), body);
    let shown = |(a, ..): &&(usize, usize, String)| *a >= start && *a < start + h;
    let play = app.agent.view.transcript().blocks().iter().filter(shown).map(|(a, _, c)| (Rect { x: body.x + (w as u16).saturating_sub(2), y: body.y + (a - start) as u16, width: 2, height: 1 }, c.clone())).collect::<Vec<_>>();
    fr.play_buttons = play;
    if on && row >= start && row < start + h {
        let x: usize = tr.rows()[row].chars().take(col).map(|c| unicode_width::UnicodeWidthChar::width(c).unwrap_or(0)).sum();
        f.set_cursor_position((body.x + (x as u16).min(body.width.saturating_sub(1)), body.y + (row - start) as u16));
    }
}

#[cfg(test)]
#[path = "thread_probe_tests.rs"]
mod probe;

#[cfg(test)]
#[path = "thread_tests.rs"]
mod tests;
