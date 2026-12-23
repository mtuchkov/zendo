//! The keys help, and the texts of the questions that name keys of the keymap.
use super::{
    App, Block, Cache, Clear, Constraint, Frame, Layout, Line, Modifier, Paragraph, Rect, Span,
    Style, Theme, UnicodeWidthStr,
};
use crate::core::app::query;
use crate::core::app::{code_nav, info};
use crate::core::screen::help::KeyHelp;
use crate::core::screen::rekey::KeyTarget;
use crate::keys::{ACTIONS, Pane};
use std::collections::BTreeSet;

/// The area of the help in `area`: as high as its longest column, one column wide for each 72 chars, at the center.
pub(super) fn help_rect(app: &App, t: &Theme, area: Rect) -> Rect {
    let cols = help_columns(app, t, area.height);
    let h = cols.iter().map(Vec::len).max().unwrap_or(0) as u16 + KeyHelp::FOOTER_ROWS + 1;
    super::layers::centered(area, 72 * cols.len() as u16, h)
}

/// All keys of the pane where the help key was pressed, and the global keys, from the keymap, in
/// groups (PANES-30); under them the keymap file and the version (PANES-31). `r` is the area of
/// its layer.
pub(super) fn draw_help(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, r: Rect) {
    let cols = help_columns(app, t, r.height);
    f.render_widget(Clear, r);
    f.render_widget(Block::new().style(Style::new().bg(t.panel).fg(t.fg)), r);
    let fh = KeyHelp::FOOTER_ROWS.min(r.height);
    let keys = Rect {
        y: r.y + 1,
        height: r.height.saturating_sub(fh + 1),
        ..r
    };
    let bottom = Rect {
        y: r.y + r.height - fh,
        height: fh,
        ..r
    };
    let n = cols.len() as u32;
    let areas = Layout::horizontal((0..n).map(|_| Constraint::Ratio(1, n))).split(keys);
    for (col, a) in cols.into_iter().zip(areas.iter()) {
        let lines: Vec<Line> = col
            .into_iter()
            .enumerate()
            .map(|(i, row)| row.line(app, t, a.x, a.y + i as u16, &mut fr.key_targets))
            .collect();
        f.render_widget(Paragraph::new(lines), *a);
    }
    let package = concat!("zendo ", env!("CARGO_PKG_VERSION"));
    let version = Some(query::machine(app).version.as_str())
        .filter(|line| !line.is_empty())
        .unwrap_or(package);
    query::key_help(app).draw(f, bottom, version, Style::new().fg(t.dim));
}

/// The rows of the help in columns for an area of `height` rows, above its footer: a section for
/// each pane that the help shows, after a free row.
fn help_columns(app: &App, t: &Theme, height: u16) -> Vec<Vec<Row>> {
    // While the pane `code` applies, its keys come above the keys of the mode (NAV-21).
    let sections = query::key_help(app).view(code_nav::applies(app));
    let mut groups = Vec::new();
    for each in sections {
        let mut section = help_section(t, each);
        if !groups.is_empty() {
            section[0].insert(0, Row::Text(Line::raw("")));
        }
        groups.append(&mut section);
    }
    columns(
        groups,
        height.saturating_sub(KeyHelp::FOOTER_ROWS + 1) as usize,
    )
}

/// A row of the help: a heading, or the keys and the help of an action.
enum Row {
    Text(Line<'static>),
    Action(Pane, &'static str),
}

impl Row {
    /// The line at column `x`, row `y`; each key of an action is a target of a click (REKEY-1).
    fn line(
        self,
        app: &App,
        t: &Theme,
        x: u16,
        y: u16,
        targets: &mut Vec<(Rect, KeyTarget)>,
    ) -> Line<'static> {
        let (pane, name) = match self {
            Row::Text(l) => return l,
            Row::Action(p, n) => (p, n),
        };
        let help = info::names(app).fill(
            ACTIONS
                .iter()
                .find(|a| a.pane == pane && a.name == name)
                .map_or("", |a| a.help),
        );
        let help = if info::agent_can(app, name) {
            help
        } else {
            format!("{help} (not with {})", info::agent_label(app))
        };
        let mut spans = vec![Span::raw("  ")];
        spans.extend(super::rekey::help_keys(
            app,
            t,
            pane,
            name,
            x + 2,
            y,
            targets,
        ));
        let width: usize = spans.iter().map(|s| s.content.width()).sum();
        spans.push(Span::raw(" ".repeat(18usize.saturating_sub(width))));
        spans.push(Span::styled(help, Style::new().fg(t.dim)));
        Line::from(spans)
    }
}

/// The keys of one pane, a list of rows for each group: the name of the pane, then each group
/// with its heading and its actions.
fn help_section(t: &Theme, pane: Pane) -> Vec<Vec<Row>> {
    let mut groups = vec![vec![Row::Text(Line::styled(
        format!("  {}", pane.name().to_uppercase()),
        Style::new().fg(t.acc).add_modifier(Modifier::BOLD),
    ))]];
    let mut seen = BTreeSet::new();
    let mut group = None;
    // Two actions with one help (the edges): one row.
    for a in ACTIONS
        .iter()
        .filter(|a| a.pane == pane && seen.insert(a.help))
    {
        if group != Some(a.group) {
            if group.is_some() {
                groups.push(Vec::new());
            }
            groups
                .last_mut()
                .expect("a group")
                .push(Row::Text(Line::styled(
                    format!("  {}", a.group.name()),
                    Style::new().fg(t.acc2),
                )));
            group = Some(a.group);
        }
        groups
            .last_mut()
            .expect("a group")
            .push(Row::Action(pane, a.name));
    }
    groups
}

/// The groups in columns of at most `height` lines; a group stays whole in one column.
fn columns<T>(groups: Vec<Vec<T>>, height: usize) -> Vec<Vec<T>> {
    let mut cols: Vec<Vec<T>> = vec![Vec::new()];
    for g in groups {
        if cols
            .last()
            .is_some_and(|c| !c.is_empty() && c.len() + g.len() > height)
        {
            cols.push(g);
        } else {
            cols.last_mut().expect("a column").extend(g);
        }
    }
    cols
}

/// The question of the first start, over the screen while the music plays: keep the lofi music on
/// at each start, or turn it off (LOFI-12). Its two answers take a click.
/// It names the key of the music from the keymap (KEYMAP-11).
pub(super) fn music_question(app: &App) -> String {
    let stops = app
        .keys
        .key(Pane::Global, "music")
        .map_or("The [music] button stops and starts".to_string(), |key| {
            format!("The [music] button and {key} stop and start")
        });
    format!(
        "zendo plays calm lofi music that it makes itself. Keep it on at each start? {stops} it any time."
    )
}

/// The two answers of a question, each with its key of the keymap (KEYMAP-11).
pub(super) fn answers(app: &App, yes: &str, no: &str) -> (String, String) {
    let answer = |text: &str, action| {
        format!(
            "[ {text}{} ]",
            app.keys
                .key(Pane::Question, action)
                .map(|key| format!(" · {key}"))
                .unwrap_or_default()
        )
    };
    (answer(yes, "yes"), answer(no, "no"))
}
