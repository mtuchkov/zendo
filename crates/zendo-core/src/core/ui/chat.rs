//! The chat pane: the thread and the input.
use super::chat_buttons::{draw_agent_column, draw_agent_row};
use super::chat_input::{draw_input, draw_picks};
use super::{
    ALL_KEY, App, Block, Cache, Clear, Focus, Frame, Line, Modifier, Paragraph, Pass, Rect, Span,
    Style, Theme, button_label, chat_places, draw_doc_line, draw_pane_terminal, pulse_bg,
    transcript_chip_rects, transcript_holds,
};
use crate::core::app;
use crate::core::app::query;
use crate::core::app::{info, side_info};
use crate::core::shared::paint::ChatLook;
use crate::core::shared::session::TERMINALS;
use crate::keys::Pane;
use crate::text::select::Region;
use crate::text::terminal;

pub(in crate::core) fn draw_panel(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let pass = fr.pass;
    f.render_widget(Block::new().style(Style::new().bg(t.panel)), area);
    // A thin rule on the left edge separates the panel from the note.
    let places = chat_places(app, area);
    let (side, inner) = (places.side, places.inner);
    let (in_row, shown) = (places.agents.is_some(), shown_session(app));
    let row = Rect {
        x: area.x + 3,
        width: inner.width,
        height: 1,
        ..area
    };
    match places.agents {
        Some(labels) => draw_agent_row(f, app, fr, t, labels, (row, shown)),
        None => draw_agent_column(f, app, fr, t, (side, shown)),
    };
    draw_terminals(f, app, fr, t, side, !in_row);
    if let Some(row) = places.tabs {
        super::side_tabs::draw(f, app, fr, t, row);
    }
    // A terminal shows in place of the thread and the input (TERM-37, TERM-40); `update` gave
    // it the size of its area (LAYOUT-3).
    let (Some(rows), None) = (places.rows, query::agent(app).pane_slot()) else {
        let n = query::agent(app).pane_slot().unwrap_or_default();
        return draw_pane_terminal(
            f,
            app,
            fr,
            t,
            n,
            Rect { height: 1, ..inner },
            places.terminal,
        );
    };
    let w = inner.width as usize;
    let (in_w, in_h) = (rows.in_w, rows.in_h);
    fr.input_width = in_w;
    let (head, body, bg, doc, input, picks) = (
        rows.head, rows.body, rows.bg, rows.doc, rows.input, rows.picks,
    );
    (fr.input_rect, fr.doc_line) = (Some(input), draw_doc_line(f, app, t, doc));
    draw_picks(f, app, t, picks);
    draw_head(f, app, t, pass, head, w);
    draw_thread(f, app, fr, t, body, w);
    draw_processes(f, app, fr, t, bg);
    let focused = query::focus(app) == Focus::Claude && !query::agent(app).transcript_on();
    let hint = query::agent(app)
        .input_empty(side_info::input_slot(app))
        .then(|| input_hint(app, pass, &info::key(app)));
    draw_input(f, app, fr, t, (input, focused, hint), (in_h, in_w));
}

/// The background line above the chat input of the thread that the chat shows, and the open list
/// above it: the places of the mark, of the names and of the `×` go into the cache for the mouse
/// (VIEW-1, BG-1, BG-3, BG-8, BG-11, BG-12).
fn draw_processes(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let key = side_info::thread_key(app);
    let look = (area, Style::new().fg(t.dim));
    let (toggle, buttons) = query::agent(app).draw_processes(f, look, &key, fr.now().instant);
    if toggle.is_some() {
        fr.bg_toggle = toggle;
    }
    fr.bg_buttons.extend(buttons);
}

/// The head of the thread: the name of the agent, and `ALL NOTES` on the right when the chat
/// takes all notes.
fn draw_head(f: &mut Frame, app: &App, t: &Theme, pass: Pass, head: Rect, w: usize) {
    let dim = Style::new().fg(t.dim);
    // The chat tools say whether the open document goes; only all notes show here (CLAUDE-58).
    let scope = if info::scope(app, pass) == ALL_KEY {
        "ALL NOTES"
    } else {
        ""
    };
    let agent = info::profile(app).map_or("AGENT".to_string(), |p| p.name.to_uppercase());
    let left = agent.as_str();
    let pad = w.saturating_sub(left.len() + scope.len());
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(left, dim.add_modifier(Modifier::BOLD)),
            Span::raw(" ".repeat(pad)),
            Span::styled(scope, dim),
        ])),
        head,
    );
}

/// The transcript in `body`, `w` columns wide, and the count of the rows that wait below it.
fn draw_thread(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, body: Rect, w: usize) {
    fr.regions.push((Region::Panel, body));
    // `update` laid the rows of the window in the model of the thread, froze them while the
    // transcript has the keys, and fitted its scroll; the draw takes the same rows and the same
    // first row, colors the rows of the screen, and changes nothing (MODEL-7, LAYOUT-3, VIEW-1).
    let (now, hold) = (fr.now(), transcript_holds(app));
    let key = info::key(app);
    let focused = query::focus(app) == Focus::Claude;
    let look = ChatLook {
        theme: t,
        decor: fr.decor(),
        now,
    };
    let (chips, start, play, new) =
        query::agent(app).draw_transcript(f, (body, w), (&key, hold, focused), look);
    fr.transcript_chips = transcript_chip_rects(&chips, body, start);
    fr.play_buttons = play;
    draw_new_rows(f, t, body, new);
}

/// The count of the rows that wait below the frozen transcript, over its last row (PANES-53).
fn draw_new_rows(f: &mut Frame, t: &Theme, body: Rect, new: usize) {
    if new == 0 || body.height == 0 {
        return;
    }
    let text = format!("↓ {new} new row{} · End", if new == 1 { "" } else { "s" });
    let row = Rect {
        y: body.bottom() - 1,
        height: 1,
        ..body
    };
    f.render_widget(Clear, row);
    f.render_widget(
        Paragraph::new(Line::styled(text, Style::new().fg(t.acc))).style(Style::new().bg(t.panel)),
        row,
    );
}

/// The hint of the empty input: where a question goes, and the keys for it.
fn input_hint(app: &App, pass: Pass, key: &str) -> String {
    let busy = query::agent(app)
        .threads()
        .get(key)
        .is_some_and(|th| th.busy.is_some());
    if query::agent(app).slot_runs(query::state(app).session.min(app::SESSIONS - 1)) {
        format!(
            "goes to {}, which queues it while it works",
            info::names(app).cli
        )
    } else if busy {
        let send = app
            .keys
            .key(Pane::Chat, "send")
            .map(|k| format!("{k} queues the next question"));
        let stop = app
            .keys
            .key(Pane::Chat, "back")
            .map(|k| format!("{k} stops"));
        send.into_iter().chain(stop).collect::<Vec<_>>().join(" · ")
    } else if let Some(about) = query::agent(app).context_about(side_info::input_slot(app)) {
        let about = if about.is_empty() { "it" } else { about };
        format!(
            "ask about {about}{}",
            app.keys
                .key(Pane::Chat, "send")
                .map(|k| format!(", or press {k}"))
                .unwrap_or_default()
        )
    } else if info::scope(app, pass) == ALL_KEY {
        "ask about all notes".to_string()
    } else {
        format!("ask about this {}", info::file_word(app))
    }
}

/// The session that the chat pane shows: the terminal in the chat pane, else the active agent
/// session (CLAUDE-32, TERM-15).
fn shown_session(app: &App) -> usize {
    query::agent(app)
        .pane_slot()
        .unwrap_or(query::state(app).session)
}

/// The buttons of the terminals on the right edge, in the color of the text, and the one in the chat
/// pane in the accent color: `F5`, then each `[>]`, then `[+]` while a `[>]` is free (TERM-53). Under the agent buttons when they are on the right edge, after a line; else from the top of the
/// edge (TERM-14, TERM-15).
fn draw_terminals(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    t: &Theme,
    area: Rect,
    under_agents: bool,
) {
    let w = area.width as usize;
    let rule = area.y + 2 + 2 * app::SESSIONS as u16;
    if under_agents && rule < area.bottom() {
        f.render_widget(
            Paragraph::new("─".repeat(w)).style(Style::new().fg(t.dim)),
            Rect {
                y: rule,
                height: 1,
                ..area
            },
        );
    }
    let top = if under_agents { rule + 2 } else { area.y + 2 };
    let terms: Vec<usize> = (0..TERMINALS)
        .filter(|i| *i == 0 || query::agent(app).slot_runs(terminal::shell(*i)))
        .collect();
    let plus = top + 2 * terms.len() as u16;
    if terms.len() < TERMINALS && plus < area.bottom() {
        let r = Rect {
            y: plus,
            height: 1,
            ..area
        };
        f.render_widget(
            Paragraph::new(Line::styled(
                format!("{:^w$}", "[+]"),
                Style::new().fg(t.fg).add_modifier(Modifier::BOLD),
            )),
            r,
        );
        fr.new_terminal_button = Some(r);
    }
    for (y, n) in terms
        .into_iter()
        .enumerate()
        .map(|(k, i)| (top + 2 * k as u16, terminal::shell(i)))
        .filter(|(y, _)| *y < area.bottom())
    {
        let r = Rect {
            y,
            height: 1,
            ..area
        };
        let bg = pulse_bg(
            app,
            t,
            n,
            if n == shown_session(app) { t.acc } else { t.fg },
            fr.now(),
        );
        let label = button_label(app, n);
        f.render_widget(
            Paragraph::new(Line::styled(
                format!("{label:^w$}"),
                Style::new().bg(bg).fg(t.bg).add_modifier(Modifier::BOLD),
            )),
            r,
        );
        fr.session_buttons.push((r, n));
    }
}
