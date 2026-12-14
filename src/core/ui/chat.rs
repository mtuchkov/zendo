//! The chat pane: the thread and the input.
use super::{ALL_KEY, App, Block, Cache, Clear, Focus, Frame, Line, Modifier, Paragraph, Pass, Rect, Span, Style, Theme, UnicodeWidthStr, agent_bg, agent_label, button_label, chat_places, chip_rects, chip_spans_at, chip_styles, draw_doc_line, draw_pane_terminal, pulse_bg, transcript_chip_rects, transcript_holds};

pub(crate) fn draw_panel(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let pass = fr.pass;
    f.render_widget(Block::new().style(Style::new().bg(t.panel)), area);
    // A thin rule on the left edge separates the panel from the note.
    let places = chat_places(app, area);
    let (side, inner) = (places.side, places.inner);
    let in_row = places.agents.is_some();
    match places.agents {
        Some(labels) => draw_agent_row(f, app, fr, t, labels, Rect { x: area.x + 3, width: inner.width, height: 1, ..area }),
        None => draw_agent_column(f, app, fr, t, side),
    };
    draw_terminals(f, app, fr, t, side, !in_row);
    if let Some(row) = places.tabs {
        super::side_tabs::draw(f, app, fr, t, row);
    }
    // A terminal shows in place of the thread and the input (TERM-37, TERM-40); `update` gave
    // it the size of its area (LAYOUT-3).
    let (Some(rows), None) = (places.rows, app.agent.cli().pane()) else {
        let n = app.agent.cli().pane().unwrap_or_default();
        return draw_pane_terminal(f, app, fr, t, n, Rect { height: 1, ..inner }, places.terminal);
    };
    let w = inner.width as usize;
    let (in_w, in_h) = (rows.in_w, rows.in_h);
    fr.input_width = in_w;
    let (head, body, bg, doc, input, picks) = (rows.head, rows.body, rows.bg, rows.doc, rows.input, rows.picks);
    (fr.input_rect, fr.doc_line) = (Some(input), draw_doc_line(f, app, t, doc));
    if let Some(p) = crate::core::app::info::composer(app).at() {
        draw_at(f, t, picks, p);
    } else if crate::core::app::info::composer(app).slash().open {
        draw_slash(f, t, picks, crate::core::app::info::composer(app).slash());
    }

    let dim = Style::new().fg(t.dim);
    // The chat tools say whether the open document goes; only all notes show here (CLAUDE-58).
    let scope = if crate::core::app::info::scope(app, pass) == ALL_KEY { "ALL NOTES" } else { "" };
    let agent = crate::core::app::info::profile(app).map_or("AGENT".to_string(), |p| p.name.to_uppercase());
    let left = agent.as_str();
    let pad = w.saturating_sub(left.len() + scope.len());
    f.render_widget(Paragraph::new(Line::from(vec![Span::styled(left, dim.add_modifier(Modifier::BOLD)), Span::raw(" ".repeat(pad)), Span::styled(scope, dim)])), head);

    fr.regions.push((crate::text::select::Region::Panel, body));
    // `update` laid the rows of the window in the model of the thread, froze them while the
    // transcript has the keys, and fitted its scroll; the draw takes the same rows and the same
    // first row, colors the rows of the screen, and changes nothing (MODEL-7, LAYOUT-3, VIEW-1).
    let (now, hold, h) = (fr.now(), transcript_holds(app), body.height as usize);
    let key = crate::core::app::info::key(app);
    let (rows, new) = app.agent.view().drawn((&key, w), hold, app.agent.threads(), now);
    let rows = rows.keyed(&app.keys).lit(fr.decor());
    let start = app.agent.view().start_rows(&rows, h, hold).min(rows.len());
    let window = rows.window(start..start + h, |row| row.line(t));
    fr.transcript_chips = transcript_chip_rects(&window.chips, body, start);
    super::thread::draw_transcript(f, app, fr, t, body, (window, &rows), (w, start));
    draw_new_rows(f, t, body, new);
    super::background::draw(f, app, fr, t, bg);
    draw_input(f, app, fr, t, input, (in_h, in_w));
}

/// The count of the rows that wait below the frozen transcript, over its last row (PANES-53).
fn draw_new_rows(f: &mut Frame, t: &Theme, body: Rect, new: usize) {
    if new == 0 || body.height == 0 {
        return;
    }
    let text = format!("↓ {new} new row{} · End", if new == 1 { "" } else { "s" });
    let row = Rect { y: body.bottom() - 1, height: 1, ..body };
    f.render_widget(Clear, row);
    f.render_widget(Paragraph::new(Line::styled(text, Style::new().fg(t.acc))).style(Style::new().bg(t.panel)), row);
}

/// The input box: the text with its chips, or a hint while it is empty.
fn draw_input(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, input: Rect, (in_h, in_w): (u16, usize)) {
    let pass = fr.pass;
    let key = crate::core::app::info::key(app);
    f.render_widget(Block::new().style(Style::new().bg(t.bg)), input);
    let box_in = Rect { x: input.x + 1, y: input.y + 1, width: input.width.saturating_sub(2), height: in_h };
    let focused = app.focus == Focus::Claude && !app.agent.view().transcript().on();
    // The cursor on a chat tool: the input shows no cursor (TOOLS-10).
    let typing = focused && crate::core::app::chip_keys::tools::cursor(app).is_none();
    let mark = Span::styled("› ", Style::new().fg(if focused { t.acc } else { t.dim }));
    let text_area = Rect { x: box_in.x + 2, width: box_in.width.saturating_sub(2), ..box_in };
    if crate::core::app::info::composer(app).input().is_empty() {
        let hint = input_hint(app, pass, &key);
        let room = text_area.width as usize;
        let hint = if hint.width() <= room { hint } else { hint.chars().take(room.saturating_sub(1)).collect::<String>() + "…" };
        f.render_widget(Paragraph::new(Line::from(vec![mark, Span::styled(hint, Style::new().fg(t.dim))])), Rect { height: 1, ..box_in });
        if typing {
            f.set_cursor_position((text_area.x, text_area.y));
        }
        return;
    }
    let segs = crate::core::app::info::composer(app).input().segments(in_w);
    let (vrow, vx) = crate::core::app::info::composer(app).input().cursor_visual(&segs, in_w);
    let top = vrow.saturating_sub(in_h as usize - 1);
    let chip = chip_styles(t);
    let hot = crate::core::app::info::composer(app).chip_in_focus();
    let gone = crate::core::app::info::composer(app).gone(app.docs.library_view().absent);
    let lines: Vec<Line> = segs
        .iter()
        .skip(top)
        .take(in_h as usize)
        .map(|sg| {
            let text: String = crate::core::app::info::composer(app).input().lines[sg.line].chars().skip(sg.start).take(sg.end - sg.start).collect();
            let hot = hot.filter(|(row, ..)| *row == sg.line).map(|(_, a, b)| (a, b, Style::new().fg(t.bg).bg(t.acc).add_modifier(Modifier::BOLD)));
            Line::from(chip_spans_at(&text, sg.start, Style::new().fg(t.fg), chip, hot, &gone))
        })
        .collect();
    let rows: Vec<(&str, usize, usize)> = segs.iter().skip(top).take(in_h as usize).map(|sg| (crate::core::app::info::composer(app).input().lines[sg.line].as_str(), sg.start, sg.end)).collect();
    fr.chip_rects = chip_rects(text_area, &rows);
    f.render_widget(Paragraph::new(Line::from(mark)), Rect { height: 1, width: 2, ..box_in });
    f.render_widget(Paragraph::new(lines), text_area);
    if typing {
        f.set_cursor_position((text_area.x + (vx as u16).min(text_area.width.saturating_sub(1)), text_area.y + (vrow - top) as u16));
    }
}

fn input_hint(app: &App, pass: Pass, key: &str) -> String {
    let busy = app.agent.threads().get(key).is_some_and(|th| th.busy.is_some());
    if app.agent.cli().running(app.state.session.min(crate::core::app::SESSIONS - 1)) {
        format!("goes to {}, which queues it while it works", crate::core::app::info::names(app).cli)
    } else if busy {
        let send = app.keys.key(crate::keys::Pane::Chat, "send").map(|k| format!("{k} queues the next question"));
        let stop = app.keys.key(crate::keys::Pane::Chat, "back").map(|k| format!("{k} stops"));
        send.into_iter().chain(stop).collect::<Vec<_>>().join(" · ")
    } else if crate::core::app::info::composer(app).has_context() {
        let about = if crate::core::app::info::composer(app).about().is_empty() { "it" } else { crate::core::app::info::composer(app).about() };
        format!("ask about {about}{}", app.keys.key(crate::keys::Pane::Chat, "send").map(|k| format!(", or press {k}")).unwrap_or_default())
    } else if crate::core::app::info::scope(app, pass) == ALL_KEY {
        "ask about all notes".to_string()
    } else {
        format!("ask about this {}", crate::core::app::info::file_word(app))
    }
}

/// The file suggestions of `@`: 4 at a time, a page that follows the selection.
fn draw_at(f: &mut Frame, t: &Theme, area: Rect, p: &crate::core::app::AtPick) {
    let dim = Style::new().fg(t.dim);
    if p.hits.is_empty() {
        f.render_widget(Paragraph::new(Line::styled(format!("  no {} matches @{}", if p.templates { "template" } else { "file" }, p.query), dim)), area);
        return;
    }
    let rows = crate::core::app::AT_ROWS;
    let start = p.sel / rows * rows;
    let w = area.width as usize;
    let lines: Vec<Line> = p
        .hits
        .iter()
        .enumerate()
        .skip(start)
        .take(rows)
        .map(|(i, rel)| {
            let text = rel.display().to_string();
            let room = w.saturating_sub(4);
            let text = if text.width() > room { format!("…{}", text.chars().rev().take(room.saturating_sub(1)).collect::<Vec<_>>().into_iter().rev().collect::<String>()) } else { text };
            let page = if i == start && p.hits.len() > rows { format!(" {}/{}", start / rows + 1, p.hits.len().div_ceil(rows)) } else { String::new() };
            let line = Line::from(vec![Span::styled(if i == p.sel { "› " } else { "  " }, Style::new().fg(t.acc)), Span::styled(text, Style::new().fg(t.fg)), Span::styled(page, dim)]);
            if i == p.sel { line.style(Style::new().bg(t.sel)) } else { line }
        })
        .collect();
    f.render_widget(Paragraph::new(lines), area);
}

/// The slash commands of the agent that match: 4 at a time, a page that follows the selection.
fn draw_slash(f: &mut Frame, t: &Theme, area: Rect, s: &crate::core::app::Slash) {
    let dim = Style::new().fg(t.dim);
    if s.hits.is_empty() {
        f.render_widget(Paragraph::new(Line::styled("  no command of the agent matches", dim)), area);
        return;
    }
    let rows = crate::core::app::AT_ROWS;
    let start = s.sel / rows * rows;
    let w = area.width as usize;
    let lines: Vec<Line> = s
        .hits
        .iter()
        .enumerate()
        .skip(start)
        .take(rows)
        .map(|(i, c)| {
            let name = format!("/{}", c.name);
            let about: String = c.description.chars().take(w.saturating_sub(name.width() + 6)).collect();
            let line = Line::from(vec![Span::styled(if i == s.sel { "› " } else { "  " }, Style::new().fg(t.acc)), Span::styled(name, Style::new().fg(t.fg)), Span::styled(format!("  {about}"), dim)]);
            if i == s.sel { line.style(Style::new().bg(t.sel)) } else { line }
        })
        .collect();
    f.render_widget(Paragraph::new(lines), area);
}

/// The width of a session button: ` F6 `.
pub(super) const BUTTON_W: u16 = 4;

/// The shortest part of a name on a button in the row (NAMES-8).
const SHORTEST_NAME: usize = 3;

/// The texts of the buttons of the agent sessions in one row of `room` columns: the key, the name
/// and the mark of the state; the names as long as the row lets them be, not shorter than
/// `SHORTEST_NAME`. None: the row does not fit (NAMES-6, NAMES-8).
pub(super) fn agent_row(app: &App, room: usize) -> Option<Vec<String>> {
    use crate::core::app::SESSIONS;
    let names: Vec<String> = (0..SESSIONS).map(|n| crate::core::app::work::names::session_name(app, n).unwrap_or_default()).collect();
    let labels = |k: usize| -> Vec<String> { (0..SESSIONS).map(|n| format!(" {} ", agent_label(app, n, &names[n].chars().take(k).collect::<String>()))).collect() };
    let longest = names.iter().map(|s| s.chars().count()).max().unwrap_or(0);
    let lengths: Vec<usize> = if longest == 0 { vec![0] } else { (SHORTEST_NAME.min(longest)..=longest).rev().collect() };
    lengths.into_iter().map(labels).find(|l| l.iter().map(|s| s.width() + 1).sum::<usize>() <= room + 1)
}

/// The session that the chat pane shows: the terminal in the chat pane, else the active agent
/// session (CLAUDE-32, TERM-15).
fn shown_session(app: &App) -> usize {
    app.agent.cli().pane().unwrap_or(app.state.session)
}

/// The style of the button of agent session `n`: session 0 always in the third accent; of the
/// others, the one that the chat shows in the accent color, the rest in the second accent.
fn agent_style(app: &App, t: &Theme, n: usize, now: crate::core::app::At) -> Style {
    let bg = pulse_bg(app, t, n, if n != 0 && n == shown_session(app) { t.acc } else { agent_bg(t, n) }, now);
    Style::new().bg(bg).fg(t.bg).add_modifier(Modifier::BOLD)
}

/// The buttons of the agent sessions in one row above the header (CLAUDE-32). Returns the rows
/// that it takes.
fn draw_agent_row(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, labels: Vec<String>, row: Rect) -> u16 {
    let mut x = row.x;
    for (n, text) in labels.into_iter().enumerate() {
        let r = Rect { x, width: text.width() as u16, ..row };
        f.render_widget(Paragraph::new(Line::styled(text, agent_style(app, t, n, fr.now()))), r);
        fr.session_buttons.push((r, n));
        x = r.right() + 1;
    }
    1
}

/// The buttons of the agent sessions on the right edge, one under the other, with their keys and
/// the marks of the states: when the row does not fit (CLAUDE-32, NAMES-8). They take no row of
/// the chat.
fn draw_agent_column(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) -> u16 {
    let w = area.width as usize;
    for (y, n) in (0..crate::core::app::SESSIONS).map(|n| (area.y + 2 + 2 * n as u16, n)).filter(|(y, _)| *y < area.bottom()) {
        let r = Rect { y, height: 1, ..area };
        let label = button_label(app, n);
        f.render_widget(Paragraph::new(Line::styled(format!("{label:^w$}"), agent_style(app, t, n, fr.now()))), r);
        fr.session_buttons.push((r, n));
    }
    0
}

/// The buttons of the terminals on the right edge, in the color of the text, and the one in the chat
/// pane in the accent color: `F5`, then each `[>]`, then `[+]` while a `[>]` is free (TERM-53). Under the agent buttons when they are on the right edge, after a line; else from the top of the
/// edge (TERM-14, TERM-15).
fn draw_terminals(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect, under_agents: bool) {
    let w = area.width as usize;
    let rule = area.y + 2 + 2 * crate::core::app::SESSIONS as u16;
    if under_agents && rule < area.bottom() {
        f.render_widget(Paragraph::new("─".repeat(w)).style(Style::new().fg(t.dim)), Rect { y: rule, height: 1, ..area });
    }
    let top = if under_agents { rule + 2 } else { area.y + 2 };
    let terms: Vec<usize> = (0..crate::session::TERMINALS).filter(|i| *i == 0 || app.agent.cli().running(crate::session::shell(*i))).collect();
    let plus = top + 2 * terms.len() as u16;
    if terms.len() < crate::session::TERMINALS && plus < area.bottom() {
        let r = Rect { y: plus, height: 1, ..area };
        f.render_widget(Paragraph::new(Line::styled(format!("{:^w$}", "[+]"), Style::new().fg(t.fg).add_modifier(Modifier::BOLD))), r);
        fr.new_terminal_button = Some(r);
    }
    for (y, n) in terms.into_iter().enumerate().map(|(k, i)| (top + 2 * k as u16, crate::session::shell(i))).filter(|(y, _)| *y < area.bottom()) {
        let r = Rect { y, height: 1, ..area };
        let bg = pulse_bg(app, t, n, if n == shown_session(app) { t.acc } else { t.fg }, fr.now());
        let label = button_label(app, n);
        f.render_widget(Paragraph::new(Line::styled(format!("{label:^w$}"), Style::new().bg(bg).fg(t.bg).add_modifier(Modifier::BOLD))), r);
        fr.session_buttons.push((r, n));
    }
}
