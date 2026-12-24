//! The row of tabs over the note pane, in the row under the top line (docs/zendo/panes/tabs.md:
//! TABS-5, TABS-6, TABS-12; ADR 0031), with the colors of docs/zendo/panes/tab-colors.md.
use super::{
    App, Cache, Focus, Frame, Line, Modifier, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr,
};
use crate::core::agent::transcript::lay::after;
use crate::core::app::note_tabs::colors;
use crate::core::app::{lsp as app_lsp, note_tabs};
use crate::core::docs::tabs::whose::Whose;
use crate::core::shared::lsp::shows::Shows;
use std::time::Instant;

/// The close button of a tab, after its name (TABS-20).
const CROSS: &str = " ×";

/// The mark at an end of the row that has more tabs, with its space.
const MARK: u16 = 2;

/// The tabs that show, `from..to`: the active tab and as many tabs around it as fit with the marks
/// of the ends that have more (TABS-12).
pub(in crate::core) fn window(widths: &[u16], active: usize, width: u16) -> (usize, usize) {
    let n = widths.len();
    let fits = |(a, b): (usize, usize)| {
        let marks = if a > 0 { MARK } else { 0 } + if b < n { MARK } else { 0 };
        widths[a..b].iter().sum::<u16>() + marks <= width
    };
    let mut w = (active.min(n.saturating_sub(1)), (active + 1).min(n));
    loop {
        let wider = [(w.0, w.1 + 1), (w.0.wrapping_sub(1), w.1)]
            .into_iter()
            .find(|&(a, b)| a < b && b <= n && fits((a, b)));
        match wider {
            Some(next) => w = next,
            None => return w,
        }
    }
}

/// The style of a tab: the active one on the accent color, the others on the second accent as the
/// buttons of the agent sessions that the chat does not show. A tab of a file outside the checkout
/// of the session, also of another checkout, has the danger color; one of a file that the
/// checkout holds but does not own the foreign color (TABS-5, TABS-6, TABS-21, TABS-22).
fn tab_style(t: &Theme, active: bool, whose: Whose) -> Style {
    let mark = match whose {
        Whose::Outside => Some(t.danger),
        Whose::Foreign => Some(t.foreign),
        Whose::Ours => None,
    };
    match (mark, active) {
        // An inactive marked tab: its ink on the page, told apart from the active one.
        (Some(color), false) => Style::new().bg(t.bg).fg(color),
        (Some(color), true) => Style::new().bg(color).fg(t.bg).add_modifier(Modifier::BOLD),
        (None, true) => Style::new().bg(t.acc).fg(t.bg).add_modifier(Modifier::BOLD),
        (None, false) => Style::new().bg(t.acc2).fg(t.bg),
    }
}

/// Draw the tabs of the active session over the note pane, also one tab, and keep the places of the
/// tabs, of their `×` and of the marks for a click: a mark stands for the nearest hidden tab on its
/// side (TABS-5, TABS-12, TABS-18, TABS-20).
pub(in crate::core) fn draw_tabs(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, row: Rect) {
    let pass = fr.pass;
    fr.tab_buttons.clear();
    let Some(note) = note_rect(fr) else { return };
    // The right end is the one of the language server: the tabs fit in the rest (NAV-4).
    let server = draw_server(
        f,
        app,
        fr.now().instant,
        t,
        Rect {
            x: note.x,
            width: note.width,
            ..row
        },
    );
    let (paths, active) = note_tabs::tab_paths(app, pass);
    if paths.is_empty() {
        return;
    }
    let area = Rect {
        x: note.x,
        width: note.width.saturating_sub(server),
        ..row
    };
    // A single tab has no `×`: the last tab does not close.
    let cross = if paths.len() > 1 { CROSS } else { "" };
    let (names, widths) = tab_names(&paths, cross, area.width);
    let (from, to) = window(&widths, active, area.width);
    let mut spans = vec![Span::styled(
        if from > 0 { "‹ " } else { "" },
        Style::new().fg(t.acc),
    )];
    let button = |x: u16, w: u16| {
        Rect {
            x,
            y: area.y,
            width: w,
            height: 1,
        }
        .intersection(area)
    };
    if from > 0 {
        fr.tab_buttons.push((button(area.x, MARK), from - 1, false));
    }
    let mut x = area.x + if from > 0 { MARK } else { 0 };
    for i in from..to {
        spans.extend([
            Span::styled(
                names[i].clone(),
                tab_style(t, i == active, colors::whose(app, &paths[i])),
            ),
            Span::raw(" "),
        ]);
        let w = widths[i] - 1;
        if !cross.is_empty() {
            // The `×` and the space after it: the close button.
            fr.tab_buttons.push((button(x + w - 2, 2), i, true));
        }
        fr.tab_buttons.push((button(x, w), i, false));
        x += widths[i];
    }
    if to < names.len() {
        spans.push(Span::styled(" ›", Style::new().fg(t.acc)));
        fr.tab_buttons.push((button(x, MARK), to, false));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// The area of the note pane on the screen, when it shows.
fn note_rect(fr: &Cache) -> Option<Rect> {
    fr.pane_rects
        .iter()
        .find(|(p, _)| *p == Focus::Note)
        .map(|(_, r)| *r)
}

/// The texts of the tabs in a row `width` wide, and the width of each with the space after it. A
/// name wider than the pane is cut, so that the marks of both ends fit (TABS-12).
fn tab_names(paths: &[String], cross: &str, width: u16) -> (Vec<String>, Vec<u16>) {
    let most = (width as usize)
        .saturating_sub(2 * MARK as usize + 3 + cross.width())
        .max(1);
    let names: Vec<String> = paths
        .iter()
        .map(|p| format!(" {}{cross} ", cut(name(p), most)))
        .collect();
    let widths = names.iter().map(|s| s.width() as u16 + 1).collect();
    (names, widths)
}

/// The right end of the tab row in `area`: the language server of the active checkout while it
/// reads the code, with a live animation and its progress (NAV-4), or the time of its next start
/// (LSP-16). The columns that it takes, with the space before it.
fn draw_server(f: &mut Frame, app: &App, now: Instant, t: &Theme, area: Rect) -> u16 {
    let Some(text) = app_lsp::shows(app).and_then(|shows| server_text(&shows, now, area.width))
    else {
        return 0;
    };
    let width = text.width() as u16;
    let at = Rect {
        x: area.x + area.width - width,
        width,
        ..area
    };
    f.render_widget(Paragraph::new(text).style(Style::new().fg(t.dim)), at);
    width + 1
}

/// The text of the language server on a tab row `width` columns wide: it takes at most half of
/// the row, so the active tab keeps its room: the whole text while it fits there, else the short
/// one, else none (NAV-4, LSP-16, TABS-12).
pub(in crate::core) fn server_text(shows: &Shows, now: Instant, width: u16) -> Option<String> {
    let (whole, short) = match shows {
        Shows::Reading { since, .. } => {
            let spin = after::spin(now.saturating_duration_since(*since));
            (
                format!("{spin} {}", shows.text(now)),
                format!("{spin} {}", shows.short(now))
                    .trim_end()
                    .to_string(),
            )
        }
        Shows::Waits { .. } => (shows.text(now), shows.short(now)),
    };
    [whole, short]
        .into_iter()
        .find(|text| text.width() <= usize::from(width / 2))
}

/// The name, cut to `most` columns of the screen with `…` at its end.
fn cut(name: &str, most: usize) -> String {
    if name.width() <= most {
        return name.to_string();
    }
    let mut w = 0;
    let head: String = name
        .chars()
        .take_while(|c| {
            w += unicode_width::UnicodeWidthChar::width(*c).unwrap_or(0);
            w < most
        })
        .collect();
    head + "…"
}

/// The file name of a tab.
fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

#[cfg(test)]
#[path = "tab_row_tests.rs"]
mod tests;
