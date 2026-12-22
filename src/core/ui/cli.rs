//! The session view: the screen of a Claude Code session, and the bottom line of zendo with the five
//! agent sessions and their states (docs/zendo/sessions.md).
use super::{
    App, Block, Cache, Color, Constraint, Focus, Frame, Layout, Line, Modifier, Paragraph, Rect,
    Region, Span, Style, Theme, theme,
};
use crate::core::app;
use crate::core::app::query;
use crate::core::app::work::names;
use crate::core::app::{SESSIONS, attention, hold, side_info};
use crate::core::shared::session;
use crate::core::shared::session::TERMINALS;
use crate::core::shared::session::agent as agent_slot;
use crate::core::ui::thread;
use crate::keys;
use crate::text::decor::Decor;
use crate::text::select;
use crate::text::session_ids as ids;
use ratatui::buffer::Buffer;

fn color(c: vt100::Color) -> Color {
    match c {
        vt100::Color::Default => Color::Reset,
        vt100::Color::Idx(i) => Color::Indexed(i),
        vt100::Color::Rgb(r, g, b) => Color::Rgb(r, g, b),
    }
}

fn style(c: &vt100::Cell) -> Style {
    let marks = [
        (c.bold(), Modifier::BOLD),
        (c.dim(), Modifier::DIM),
        (c.italic(), Modifier::ITALIC),
        (c.underline(), Modifier::UNDERLINED),
        (c.inverse(), Modifier::REVERSED),
    ];
    marks.into_iter().filter(|(on, _)| *on).fold(
        Style::new().fg(color(c.fgcolor())).bg(color(c.bgcolor())),
        |s, (_, m)| s.add_modifier(m),
    )
}

/// Paint the screen of a session into `area`; the cursor, when the program shows it.
fn paint(s: &vt100::Screen, buf: &mut Buffer, area: Rect) -> Option<(u16, u16)> {
    let cells = (0..area.height).flat_map(|row| (0..area.width).map(move |col| (row, col)));
    for (row, col) in cells {
        let (Some(c), cell) = (s.cell(row, col), &mut buf[(area.x + col, area.y + row)]) else {
            continue;
        };
        if c.is_wide_continuation() {
            cell.reset();
            continue;
        }
        cell.set_symbol(if c.has_contents() { c.contents() } else { " " });
        cell.set_style(style(c));
    }
    let (row, col) = s.cursor_position();
    let shown = !s.hide_cursor() && s.scrollback() == 0 && row < area.height && col < area.width;
    shown.then_some((area.x + col, area.y + row))
}

/// A session on the full screen: its screen, which the mouse can select from (TERM-46), and the
/// bottom line.
pub(crate) fn draw_cli(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, n: usize, area: Rect) {
    let [screen, bar] = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(area);
    fr.regions.push((Region::Panel, screen));
    f.render_widget(Block::new().style(Style::reset()), screen);
    if let Some(Some(pos)) = query::agent(app)
        .cli()
        .with_screen(n, |s| paint(s, f.buffer_mut(), screen))
    {
        f.set_cursor_position(pos);
    }
    draw_cli_bar(f, app, t, (n, fr.now()), bar);
}

/// The rows of the answer in the session view that waits, on a screen `area`: the fit lays the
/// end of the thread at their width (MODEL-7).
pub(crate) fn hold_rows(area: Rect) -> Rect {
    let [screen, _] = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(area);
    Rect {
        x: screen.x + 2,
        width: screen.width.saturating_sub(4),
        ..screen
    }
}

/// The session view that waits for the end of a turn: the answer of the chat as it streams, and
/// a bottom line that says when Claude Code starts and how to stop the turn (HANDOFF-1, HANDOFF-7,
/// HANDOFF-8).
pub(crate) fn draw_hold(
    f: &mut Frame,
    app: &App,
    t: &Theme,
    area: Rect,
    (now, decor): (app::At, &Decor),
) {
    let [_, bar] = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(area);
    f.render_widget(Block::new().style(Style::new().bg(t.bg).fg(t.fg)), area);
    let inner = hold_rows(area);
    let lines = thread::panel_tail(app, t, (now, decor), inner.height as usize);
    f.render_widget(Paragraph::new(lines), inner);
    let mut spans = vec![
        Span::raw(" "),
        Span::styled(
            " CLAUDE CODE ",
            Style::new().bg(t.acc).fg(t.bg).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("  {}", hold::hold_line(app)),
            Style::new().fg(t.acc),
        ),
    ];
    spans.extend(key_spans(app, t, "leave", " back to zendo"));
    f.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::new().bg(t.bg)),
        bar,
    );
}

/// A terminal in the chat pane: a head line with its name and keys, and its screen (TERM-37).
pub(crate) fn draw_pane_terminal(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    t: &Theme,
    n: usize,
    head: Rect,
    body: Rect,
) {
    use crate::keys::Pane;
    let dim = Style::new().fg(t.dim);
    let keys = [
        app.keys.hint(Pane::Chat, "handoff", " full screen"),
        app.keys.hint(Pane::Session, "leave", " back"),
    ];
    let line = vec![
        Span::styled(name(app, n), dim.add_modifier(Modifier::BOLD)),
        Span::styled(
            keys.iter()
                .filter(|h| !h.is_empty())
                .map(|h| format!("  {h}"))
                .collect::<String>(),
            dim,
        ),
    ];
    f.render_widget(Paragraph::new(Line::from(line)), head);
    f.render_widget(Block::new().style(Style::reset()), body);
    let pos = query::agent(app)
        .cli()
        .with_screen(n, |s| paint(s, f.buffer_mut(), body))
        .flatten();
    if let Some(pos) = pos.filter(|_| query::focus(app) == Focus::Claude) {
        f.set_cursor_position(pos);
    }
    fr.regions.push((select::Region::Panel, body));
}

/// The name of session `n`: the F key of an agent session or of the `F5` terminal, `[>]` for
/// another terminal. With other keys than F6 to F10 in the keymap, the agent sessions are `0` to
/// `4` (CLAUDE-35, SESSIONS-23); with another key than F5, the first terminal is `[>]` too (TERM-48).
pub(crate) fn name(app: &App, n: usize) -> String {
    use crate::keys::Pane;
    let f_keys = (0..SESSIONS).all(|k| {
        app.keys
            .has_default_key(Pane::Global, &format!("session_{k}"))
    });
    // The terminal of a fork is named by the id of the fork (FORK-20).
    if n >= SESSIONS + TERMINALS {
        return format!("fork {}", ids::show(query::agent(app).cli().zendo_id(n)));
    }
    match n.checked_sub(SESSIONS) {
        None if f_keys => app
            .keys
            .first(Pane::Global, &format!("session_{n}"))
            .to_uppercase(),
        None => n.to_string(),
        Some(0) if app.keys.has_default_key(Pane::Global, "terminal") => {
            app.keys.first(Pane::Global, "terminal").to_uppercase()
        }
        Some(_) => "[>]".into(),
    }
}

/// The name of session `n` with the name of its Claude session after the key, if it has one
/// (NAMES-6).
pub(crate) fn titled(app: &App, n: usize) -> String {
    let key = name(app, n);
    match names::session_name(app, n).filter(|_| n < SESSIONS) {
        Some(s) => format!("{key} {s}"),
        None => key,
    }
}

/// The text of the button of agent session `n`: its key, `name` if not empty, `!` while its
/// Claude Code session waits for the user, while a question of the agent of one of its tabs waits
/// (ASIDE-20), or while the fuse holds the deliveries to it (BOARD-37), and the count of its
/// background processes while the user does not see it (CLAUDE-32, NAMES-6, SESSIONS-14, BG-6).
pub(crate) fn agent_label(app: &App, n: usize, name_part: &str) -> String {
    let key = name(app, n);
    // A question of the agent of one of its side chats or forks also waits for the user
    // (ASIDE-20), and so do the deliveries that the fuse holds (BOARD-37).
    let mut mark = if query::agent(app).cli().state(n) == Some(session::State::Waits)
        || super::side_tabs::asks(app, n)
        || query::agent(app).board_holds(n)
    {
        "!"
    } else {
        ""
    }
    .to_string();
    let key_n = app::session_key(n);
    let bg = query::bg(app).of(&key_n).count();
    if bg > 0 && key_n != side_info::thread_key(app) {
        mark.push_str(&format!(" ⏵{bg}"));
    }
    if name_part.is_empty() {
        format!("{key}{mark}")
    } else {
        format!("{key} {name_part}{mark}")
    }
}

/// The sessions on the bottom line and the buttons: the agent sessions, the `F5` terminal, and the
/// `[>]` terminals that run.
fn shown(app: &App) -> impl Iterator<Item = usize> + '_ {
    let all = SESSIONS + TERMINALS;
    (0..all).filter(|n| *n <= SESSIONS || query::agent(app).cli().running(*n))
}

/// The bottom line: the badge, the sessions with their states, and the keys of zendo.
fn draw_cli_bar(f: &mut Frame, app: &App, t: &Theme, (n, now): (usize, app::At), area: Rect) {
    let badge = if agent_slot(n) {
        " CLAUDE CODE "
    } else {
        " TERMINAL "
    };
    let mut spans = vec![
        Span::raw(" "),
        Span::styled(
            badge,
            Style::new().bg(t.acc).fg(t.bg).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
    ];
    for m in shown(app) {
        let key = titled(app, m);
        let (text, style) = match query::agent(app).cli().state(m) {
            Some(s) if m == n => (
                format!(" {key} {} ", s.word()),
                Style::new()
                    .bg(t.acc2)
                    .fg(t.bg)
                    .add_modifier(Modifier::BOLD),
            ),
            Some(s) => (
                format!(" {key} {} ", s.word()),
                Style::new().fg(if s == session::State::Waits {
                    t.acc
                } else {
                    t.fg
                }),
            ),
            None => (format!(" {key} "), Style::new().fg(t.dim)),
        };
        // A blinking session fades to the accent and back; its text to the background (ATTN-3).
        let style = match blink(app, m, now) {
            Some(_) if m == n => style.bg(pulse_bg(app, t, m, t.acc2, now)),
            Some(k) => style
                .fg(theme::mix(t.fg, t.bg, k))
                .bg(pulse_bg(app, t, m, t.bg, now)),
            None => style,
        };
        spans.push(Span::styled(text, style));
    }
    spans.extend(key_spans(app, t, "leave", " back to zendo"));
    spans.push(Span::styled(
        "   wheel: earlier lines",
        Style::new().fg(t.dim),
    ));
    // A message of zendo, such as a turn that did not stop (HANDOFF-6).
    if let Some(msg) = query::status(app).view().said {
        spans.push(Span::styled(format!("   {msg}"), Style::new().fg(t.acc)));
    }
    f.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::new().bg(t.bg)),
        area,
    );
}

/// The key of a session action and what it does, for a bottom line; none without a key (PANES-29).
fn key_spans(app: &App, t: &Theme, action: &str, text: &str) -> Vec<Span<'static>> {
    let Some(k) = app.keys.key(keys::Pane::Session, action) else {
        return Vec::new();
    };
    vec![
        Span::styled(format!("   {k}"), Style::new().fg(t.fg)),
        Span::styled(text.to_string(), Style::new().fg(t.dim)),
    ]
}

/// The text of a session button: its name, and `!` while its Claude Code session waits for the
/// user (SESSIONS-14). A session that works or is idle, and a terminal, have only the name.
pub(crate) fn button_label(app: &App, n: usize) -> String {
    let key = name(app, n);
    match query::agent(app).cli().state(n) {
        Some(session::State::Waits) if n < SESSIONS => format!("{key}!"),
        _ => key,
    }
}

/// The color of the button of agent session `n`: the third accent for session 0, which works in
/// the main checkout, also while it is the active one; the second accent for the others while
/// they are not active (CLAUDE-32).
pub(crate) fn agent_bg(t: &Theme, n: usize) -> Color {
    if n == 0 { t.acc3 } else { t.acc2 }
}

/// The background of the button of session `n`: `bg`, and while it blinks a mix of `bg` and the
/// accent (the second accent for a button in the accent color) by its pulse (ATTN-3).
pub(crate) fn pulse_bg(app: &App, t: &Theme, n: usize, bg: Color, now: app::At) -> Color {
    let to = if bg == t.acc { t.acc2 } else { t.acc };
    blink(app, n, now).map_or(bg, |k| theme::mix(bg, to, k))
}

/// The pulse of the button of slot `n` at the time `now`, 0 to 1, while it blinks: for an end of
/// its own, or of a fork of it (ATTN-3, ATTN-13).
pub(crate) fn blink(app: &App, n: usize, now: app::At) -> Option<f32> {
    let at = now.instant;
    attention::button_since(app, n).map(|t| theme::pulse(at.saturating_duration_since(t)))
}
