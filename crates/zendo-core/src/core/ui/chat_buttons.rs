//! The buttons of the agent sessions in the chat pane: in a row over the header, or on the right
//! edge.
use super::{
    App, Cache, Frame, Line, Modifier, Paragraph, Rect, Style, Theme, UnicodeWidthStr, agent_bg,
    agent_label, button_label, pulse_bg,
};
use crate::core::app;
use crate::core::app::work::names;

/// The width of a session button: ` F6 `.
pub(super) const BUTTON_W: u16 = 4;

/// The shortest part of a name on a button in the row (NAMES-8).
const SHORTEST_NAME: usize = 3;

/// The texts of the buttons of the agent sessions in one row of `room` columns: the key, the name
/// and the mark of the state; the names as long as the row lets them be, not shorter than
/// `SHORTEST_NAME`. None: the row does not fit (NAMES-6, NAMES-8).
pub(super) fn agent_row(app: &App, room: usize) -> Option<Vec<String>> {
    use crate::core::app::SESSIONS;
    let names: Vec<String> = (0..SESSIONS)
        .map(|n| names::session_name(app, n).unwrap_or_default())
        .collect();
    let labels = |k: usize| -> Vec<String> {
        (0..SESSIONS)
            .map(|n| {
                format!(
                    " {} ",
                    agent_label(app, n, &names[n].chars().take(k).collect::<String>())
                )
            })
            .collect()
    };
    let longest = names.iter().map(|s| s.chars().count()).max().unwrap_or(0);
    let lengths: Vec<usize> = if longest == 0 {
        vec![0]
    } else {
        (SHORTEST_NAME.min(longest)..=longest).rev().collect()
    };
    lengths
        .into_iter()
        .map(labels)
        .find(|l| l.iter().map(|s| s.width() + 1).sum::<usize>() <= room + 1)
}

/// The style of the button of agent session `n`: session 0 always in the third accent; of the
/// others, the session `shown` that the chat shows in the accent color, the rest in the second
/// accent.
fn agent_style(app: &App, t: &Theme, (n, shown): (usize, usize), now: app::At) -> Style {
    let bg = pulse_bg(
        app,
        t,
        n,
        if n != 0 && n == shown {
            t.acc
        } else {
            agent_bg(t, n)
        },
        now,
    );
    Style::new().bg(bg).fg(t.bg).add_modifier(Modifier::BOLD)
}

/// The buttons of the agent sessions in one row above the header (CLAUDE-32); `shown`: the
/// session that the chat shows. Returns the rows that it takes.
pub(super) fn draw_agent_row(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    t: &Theme,
    labels: Vec<String>,
    (row, shown): (Rect, usize),
) -> u16 {
    let mut x = row.x;
    for (n, text) in labels.into_iter().enumerate() {
        let r = Rect {
            x,
            width: text.width() as u16,
            ..row
        };
        f.render_widget(
            Paragraph::new(Line::styled(
                text,
                agent_style(app, t, (n, shown), fr.now()),
            )),
            r,
        );
        fr.session_buttons.push((r, n));
        x = r.right() + 1;
    }
    1
}

/// The buttons of the agent sessions on the right edge, one under the other, with their keys and
/// the marks of the states: when the row does not fit (CLAUDE-32, NAMES-8). They take no row of
/// the chat. `shown`: the session that the chat shows.
pub(super) fn draw_agent_column(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    t: &Theme,
    (area, shown): (Rect, usize),
) -> u16 {
    let w = area.width as usize;
    for (y, n) in (0..app::SESSIONS)
        .map(|n| (area.y + 2 + 2 * n as u16, n))
        .filter(|(y, _)| *y < area.bottom())
    {
        let r = Rect {
            y,
            height: 1,
            ..area
        };
        let label = button_label(app, n);
        f.render_widget(
            Paragraph::new(Line::styled(
                format!("{label:^w$}"),
                agent_style(app, t, (n, shown), fr.now()),
            )),
            r,
        );
        fr.session_buttons.push((r, n));
    }
    0
}
