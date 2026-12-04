//! The second row of tabs under the buttons of the agent sessions: the thread, then each side chat
//! of the active agent session (ASIDE-5, ASIDE-9 to ASIDE-11, ASIDE-23).
use super::*;

/// The texts of the tabs of agent session `n`: the thread by the name of the session, then each
/// side chat with its `×` and a spinner while its agent works (ASIDE-9, ASIDE-10). The key of each
/// side chat; none: the thread.
pub(crate) fn tabs(app: &App, n: usize) -> Vec<(String, Option<String>)> {
    let spin = SPIN[(app.writer.idle().as_millis() / 300) as usize % 4];
    let name = app.session_name(n).filter(|s| !s.is_empty()).unwrap_or_else(|| "thread".into());
    let sides = app.sides.of(n).iter().map(|s| {
        let t = app.threads.get(&s.key);
        let busy = if t.is_some_and(|t| t.busy.is_some()) { format!(" {spin}") } else { String::new() };
        let asks = if t.is_some_and(|t| t.asking().is_some()) { "!" } else { "" };
        (format!(" {}{asks}{busy} ", s.label()), Some(s.key.clone()))
    });
    std::iter::once((format!(" {name} "), None)).chain(sides).collect()
}

/// Shorten the texts of the tabs until they fit `room` columns, as the session buttons do: the
/// longest name loses its end, and a side chat keeps `side N` (ASIDE-9).
fn fit(mut tabs: Vec<(String, Option<String>)>, room: usize) -> Vec<(String, Option<String>)> {
    let width = |t: &[(String, Option<String>)]| t.iter().map(|(s, k)| s.width() + 1 + if k.is_some() { 2 } else { 0 }).sum::<usize>();
    let least = |s: &str, side: bool| if side { s.split_whitespace().take(2).map(|w| w.chars().count() + 1).sum::<usize>() + 2 } else { 5 };
    while width(&tabs) > room {
        let longer = tabs.iter_mut().filter(|(s, k)| s.chars().count() > least(s, k.is_some()));
        let Some((s, _)) = longer.max_by_key(|(s, _)| s.chars().count()) else { break };
        let keep: String = s.trim_end().trim_end_matches('…').chars().collect();
        *s = format!("{}… ", keep.chars().take(keep.chars().count().saturating_sub(1)).collect::<String>());
    }
    tabs
}

/// The second row at `row`, while the active agent session has a side chat; the rows that it takes
/// (ASIDE-5, ASIDE-23).
pub(crate) fn draw(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, row: Rect) -> u16 {
    let n = app.state.session.min(crate::app::SESSIONS - 1);
    if app.sides.of(n).is_empty() || row.height == 0 {
        return 0;
    }
    let shown = app.sides.shown(n).map(str::to_string);
    let mut x = row.x;
    for (text, key) in fit(tabs(app, n), row.width as usize) {
        let bg = if key == shown { t.acc } else { t.acc2 };
        let style = Style::new().bg(bg).fg(t.bg).add_modifier(Modifier::BOLD);
        let r = Rect { x, width: (text.width() as u16).min(row.right().saturating_sub(x)), height: 1, ..row };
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
    1
}
