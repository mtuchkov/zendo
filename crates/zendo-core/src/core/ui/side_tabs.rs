//! The second row of tabs under the buttons of the agent sessions: the thread, then each side chat
//! and each fork of the active agent session (ASIDE-5, ASIDE-9 to ASIDE-11, ASIDE-20, ASIDE-23),
//! and the blink of the tab of a fork (ATTN-13).
use super::{
    App, Cache, Color, Frame, Line, Modifier, Paragraph, Rect, Style, Theme, UnicodeWidthStr, theme,
};
use crate::core::app;
use crate::core::app::query;
use crate::core::app::work::names;
use crate::core::app::{SESSIONS, attention, side_info};
use std::iter;

/// The spinner of a tab whose agent works (ASIDE-10).
const SPIN: [&str; 4] = ["·  ", "·· ", "···", " ··"];

/// The second row shows: the active agent session has a side chat or a fork (ASIDE-5).
pub(in crate::core) fn shows(app: &App) -> bool {
    !query::agent(app)
        .sides()
        .of(side_info::side_session(app))
        .is_empty()
}

/// The texts of the tabs of agent session `n`: the thread by the name of the session, then each tab
/// with a spinner while its agent works and `!` while its agent asks or the fuse holds the
/// deliveries to its fork (ASIDE-9, ASIDE-10, ASIDE-20, BOARD-37). The key of each tab; none: the
/// thread.
pub(in crate::core) fn tabs(app: &App, n: usize, now: app::At) -> Vec<(String, Option<String>)> {
    let name = names::session_name(app, n)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "thread".into());
    let sides = query::agent(app).sides().of(n).iter().map(|s| {
        let t = query::agent(app).threads().get(s.key());
        let busy = t
            .and_then(|t| t.busy)
            .map(|b| format!(" {}", SPIN[(now.since(b).as_millis() / 300) as usize % 4]))
            .unwrap_or_default();
        let asks = if marked(app, s.key()) { "!" } else { "" };
        (
            format!(" {}{asks}{busy} ", s.label()),
            Some(s.key().to_string()),
        )
    });
    iter::once((format!(" {name} "), None))
        .chain(sides)
        .collect()
}

/// The tab `key` waits for the user: a question of its agent (ASIDE-20), or the deliveries to its
/// fork that the fuse holds (BOARD-37).
fn marked(app: &App, key: &str) -> bool {
    let thread = query::agent(app).threads().get(key);
    let held = side_info::id_of_key(key).is_some_and(|id| query::agent(app).board_holds(id));
    thread.is_some_and(|t| t.asking().is_some()) || held
}

/// One of the tabs of agent session `n` waits for the user (ASIDE-20, BOARD-37).
pub(in crate::core) fn asks(app: &App, n: usize) -> bool {
    n < SESSIONS
        && query::agent(app)
            .sides()
            .of(n)
            .iter()
            .any(|s| marked(app, s.key()))
}

/// Shorten the texts of the tabs until they fit `room` columns, as the session buttons do: the
/// longest name loses its end, and a tab keeps its first two words (ASIDE-9).
fn fit(mut tabs: Vec<(String, Option<String>)>, room: usize) -> Vec<(String, Option<String>)> {
    let width = |t: &[(String, Option<String>)]| {
        t.iter()
            .map(|(s, k)| s.width() + 1 + if k.is_some() { 2 } else { 0 })
            .sum::<usize>()
    };
    let least = |s: &str, side: bool| {
        if side {
            s.split_whitespace()
                .take(2)
                .map(|w| w.chars().count() + 1)
                .sum::<usize>()
                + 2
        } else {
            5
        }
    };
    while width(&tabs) > room {
        let longer = tabs
            .iter_mut()
            .filter(|(s, k)| s.chars().count() > least(s, k.is_some()));
        let Some((s, _)) = longer.max_by_key(|(s, _)| s.chars().count()) else {
            break;
        };
        let keep: String = s.trim_end().trim_end_matches('…').chars().collect();
        *s = format!(
            "{}… ",
            keep.chars()
                .take(keep.chars().count().saturating_sub(1))
                .collect::<String>()
        );
    }
    tabs
}

/// The background `bg` of the tab `key`, and while the tab of a fork blinks a mix of `bg` and the
/// accent (the second accent for the tab in the accent color) by its pulse, as a session button
/// (ATTN-3, ATTN-13).
fn tab_bg(app: &App, t: &Theme, key: Option<&str>, bg: Color, now: app::At) -> Color {
    let to = if bg == t.acc { t.acc2 } else { t.acc };
    let since = key.and_then(|k| attention::tab_since(app, k));
    since.map_or(bg, |s| theme::mix(bg, to, theme::pulse(now.since(s))))
}

/// The second row at `row`, while the active agent session has a tab: the active tab in the accent
/// color, the others in the second accent, a `×` on each tab but the thread (ASIDE-5, ASIDE-10).
pub(in crate::core) fn draw(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, row: Rect) {
    let n = side_info::side_session(app);
    if !shows(app) || row.height == 0 {
        return;
    }
    let shown = query::agent(app).sides().shown(n).map(str::to_string);
    let mut x = row.x;
    for (text, key) in fit(tabs(app, n, fr.now()), row.width as usize) {
        let bg = tab_bg(
            app,
            t,
            key.as_deref(),
            if key == shown { t.acc } else { t.acc2 },
            fr.now(),
        );
        let style = Style::new().bg(bg).fg(t.bg).add_modifier(Modifier::BOLD);
        let r = Rect {
            x,
            width: (text.width() as u16).min(row.right().saturating_sub(x)),
            height: 1,
            ..row
        };
        f.render_widget(Paragraph::new(Line::styled(text, style)), r);
        fr.side_tabs.push((r, key.clone(), false));
        x = r.right();
        if key.is_some() && x + 2 <= row.right() {
            let c = Rect { x, width: 2, ..r };
            f.render_widget(Paragraph::new(Line::styled("× ", style)), c);
            fr.side_tabs.push((c, key, true));
            x = c.right();
        }
        x += 1;
    }
}
