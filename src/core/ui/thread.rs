//! The lines of a chat thread: messages, tool uses, proposals.
use super::*;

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

pub(crate) fn panel_lines(app: &App, t: &Theme, w: usize, now: crate::app::At) -> (Vec<Line<'static>>, Blocks, super::steps::Steps, MessageChips) {
    let key = crate::app::info::key(app);
    let dim = Style::new().fg(t.dim);
    let Some(th) = app.agent.threads.get(&key).filter(|th| !th.items.is_empty() || th.busy.is_some()) else {
        let mut out = empty_thread(app, &crate::app::info::scope(app), dim, w);
        out.extend(cli_line(app, t, now));
        return (out, Vec::new(), Vec::new(), Vec::new());
    };
    let mut out: Vec<Line<'static>> = Vec::new();
    let mut blocks = Blocks::new();
    let mut steps = super::steps::Steps::new();
    let mut chips = MessageChips::new();
    for (i, it) in th.items.iter().enumerate() {
        match it {
            // A message is rendered one time: its rows are in the cache of the view under the
            // hash of its text, and the transcript is built for `update` and for the draw (VIEW-6).
            Item::User(s) => {
                let question = question_of(s);
                let made = memo::memo("user-message", memo::stamp((question, w, t)), question.len(), || user_lines_chips(question, t, w));
                let base = out.len();
                chips.extend(made.1.iter().cloned().map(|(r, x, w, c)| (r + base, x, w, c)));
                out.extend(made.0.iter().cloned());
            }
            Item::Agent(s) => {
                let made = memo::memo("agent-message", memo::stamp((s, w, t)), s.len(), || agent_blocks(s, t, w));
                let base = out.len();
                blocks.extend(made.1.iter().cloned().map(|(a, z, c)| (a + base, z + base, c)));
                out.extend(made.0.iter().cloned());
            }
            Item::Tools { uses, started, took } => {
                let (lines, rows) = super::steps::tool_lines(app, uses, took.unwrap_or_else(|| now.since(*started)), dim, w);
                steps.extend(rows.into_iter().map(|(r, u)| (r + out.len(), i, u)));
                out.extend(lines);
            }
            Item::Blocked(s) => out.extend(markdown::wrap(vec![Span::styled(format!("blocked a shell command: {s}"), dim)], w, "", "")),
            Item::Info(s) => out.push(Line::styled(s.clone(), dim.add_modifier(Modifier::ITALIC))),
            Item::Error(s) => out.extend(markdown::wrap(vec![Span::styled(s.clone(), Style::new().fg(t.del))], w, "", "")),
            Item::Question(a) => out.extend(super::questions::lines(a, t, w)),
        }
        out.push(Line::raw(""));
    }
    if let Some(start) = th.busy {
        out.push(Line::styled(super::steps::status_line(th, start, now), dim));
    }
    for q in &th.queue {
        out.extend(markdown::wrap(vec![Span::styled(format!("queued › {}", with_labels(question_of(&q.question))), dim)], w, "", "         "));
    }
    out.extend(cli_line(app, t, now));
    (out, blocks, steps, chips)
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
fn cli_line(app: &App, t: &Theme, now: crate::app::At) -> Option<Line<'static>> {
    use crate::session::State;
    let state = app.agent.cli.state(app.state.session.min(crate::app::SESSIONS - 1))?;
    let shows = app.keys.key(crate::keys::Pane::Chat, "handoff").map(|k| format!(" · {k} shows it")).unwrap_or_default();
    let spin = SPIN[(app.agent.cli.since(now.instant).as_millis() / 300) as usize % 4];
    let (text, color) = match state {
        State::Works => (format!("Claude Code works {spin}"), t.dim),
        State::Waits => ("Claude Code waits for you".to_string(), t.acc),
        State::Idle => ("Claude Code is idle".to_string(), t.dim),
    };
    Some(Line::from(vec![Span::styled(text, Style::new().fg(color)), Span::styled(shows, Style::new().fg(t.dim))]))
}

/// The question in a message that zendo sent: a replayed message has the context before it.
pub fn question_of(s: &str) -> &str {
    s.rsplit_once("\nQuestion: ").map(|(_, q)| q).or_else(|| s.strip_prefix("Question: ")).unwrap_or(s)
}

/// A message of the user: a block of the selection color, with `›` in the accent color.
pub fn user_lines(s: &str, t: &Theme, w: usize) -> Vec<Line<'static>> {
    user_lines_chips(s, t, w).0
}

/// The same, and the places of its chips: each `⟦…⟧` shows as a chip with a label from its text
/// (CLAUDE-62, CLAUDE-64).
pub(crate) fn user_lines_chips(s: &str, t: &Theme, w: usize) -> (Vec<Line<'static>>, MessageChips) {
    let (spans, contents) = message_spans(s, Style::new().fg(t.fg), chip_styles(t));
    let mut lines = markdown::wrap(spans, w.saturating_sub(1), " › ", "   ");
    if let Some(first) = lines.first_mut().and_then(|l| l.spans.first_mut()) {
        first.style = Style::new().fg(t.acc).add_modifier(Modifier::BOLD);
    }
    let lines: Vec<Line<'static>> = lines.into_iter().map(|l| tint_keep(l, t.sel, w)).collect();
    let places = chip_places(&lines, t, &contents);
    (lines, places)
}

/// The spans of a message with its chips, and the text in the marks of each chip. A label keeps
/// its words together, so that the wrap does not cut a chip between words.
fn message_spans(text: &str, base: Style, chip: [Style; 3]) -> (Vec<Span<'static>>, Vec<String>) {
    let chars: Vec<char> = text.chars().collect();
    let (mut out, mut contents, mut at) = (Vec::new(), Vec::new(), 0);
    for (a, b) in crate::app::chips::chip_ranges(text) {
        if a > at {
            out.push(Span::styled(chars[at..a].iter().collect::<String>(), base));
        }
        let content: String = chars[a + 1..b - 1].iter().collect();
        let label = crate::app::chips::label_of(&content);
        let style = if label.starts_with(crate::app::CHAT_MARK) { chip[1] } else { chip[0] };
        out.push(Span::styled(format!(" {} ", label.replace(' ', "\u{a0}")), style));
        contents.push(content);
        at = b;
    }
    if at < chars.len() {
        out.push(Span::styled(chars[at..].iter().collect::<String>(), base));
    }
    (out, contents)
}

/// The places of the chips in the wrapped lines of a message: a chip starts with its span of one
/// space, and each of its spans is a place of it.
fn chip_places(lines: &[Line<'static>], t: &Theme, contents: &[String]) -> MessageChips {
    let is_chip = |s: &Span| s.style.fg == Some(t.bg) && (s.style.bg == Some(t.acc2) || s.style.bg == Some(t.add));
    let mut k: Option<usize> = None;
    let mut out = MessageChips::new();
    for (row, l) in lines.iter().enumerate() {
        let mut x = 0u16;
        for s in &l.spans {
            let w = s.content.width() as u16;
            if is_chip(s) {
                if s.content == " " {
                    k = Some(k.map_or(0, |k| k + 1));
                }
                out.extend(k.and_then(|k| contents.get(k)).map(|c| (row, x, w, c.clone())));
            }
            x += w;
        }
    }
    out
}

/// A question with each chip as its label in marks, for one line of text.
fn with_labels(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let (mut out, at) = crate::app::chips::chip_ranges(text).into_iter().fold((String::new(), 0), |(mut out, at), (a, b)| {
        out.extend(&chars[at..a]);
        out.push_str(&format!("[{}]", crate::app::chips::label_of(&chars[a + 1..b - 1].iter().collect::<String>())));
        (out, b)
    });
    out.extend(&chars[at..]);
    out
}

/// A message of the agent: markdown on the panel. Inline code and code blocks take the color of
/// the note, so they stand out from the panel.
pub fn agent_lines(s: &str, t: &Theme, w: usize) -> Vec<Line<'static>> {
    let on_panel = Theme { panel: t.bg, ..*t };
    markdown::render(&markdown::plain(s.trim_end()), w, &on_panel, false).lines
}

/// What the chat says before the first question.
fn empty_thread(app: &App, key: &str, dim: Style, w: usize) -> Vec<Line<'static>> {
    let word = crate::app::info::file_word(app);
    let what = if key == ALL_KEY { "all notes".to_string() } else { format!("this {word}") };
    let who = crate::app::info::profile(app).map_or("The agent", |p| p.name);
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

/// Text with its chips shown as chips: `⟦label⟧` shows as ` label ` on the chip color.
pub fn chip_spans(text: &str, base: Style, chip: [Style; 3]) -> Vec<Span<'static>> {
    chip_spans_at(text, 0, base, chip, None, &[])
}

/// The styles of a chip: a selection or a file, text from the chat, and a chip whose file is gone
/// (CLAUDE-46).
pub fn chip_styles(t: &Theme) -> [Style; 3] {
    [Style::new().fg(t.bg).bg(t.acc2), Style::new().fg(t.bg).bg(t.add), Style::new().fg(t.bg).bg(t.del)]
}

/// The same for a piece of a line that starts at char `offset`; the chip at `hot` gets the accent,
/// and the chips with a label in `gone` are red.
pub fn chip_spans_at(text: &str, offset: usize, base: Style, chip: [Style; 3], hot: Option<(usize, usize, Style)>, gone: &[String]) -> Vec<Span<'static>> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    for (a, b) in crate::app::chips::chip_ranges(text) {
        if a > at {
            out.push(Span::styled(chars[at..a].iter().collect::<String>(), base));
        }
        let label: String = chars[a + 1..b - 1].iter().collect();
        let style = match hot {
            Some((ha, hb, s)) if ha == a + offset && hb == b + offset => s,
            _ if gone.iter().any(|g| *g == format!("{}{label}{}", crate::app::chips::OPEN, crate::app::chips::CLOSE)) => chip[2],
            _ if label.starts_with(crate::app::CHAT_MARK) => chip[1],
            _ => chip[0],
        };
        out.push(Span::styled(format!(" {label} "), style));
        at = b;
    }
    // A chip cut by the wrap: its marks show as spaces.
    let rest: String = chars[at..].iter().map(|c| if *c == crate::app::chips::OPEN || *c == crate::app::chips::CLOSE { ' ' } else { *c }).collect();
    if !rest.is_empty() {
        out.push(Span::styled(rest, base));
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
