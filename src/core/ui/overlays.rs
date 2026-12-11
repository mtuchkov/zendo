//! The theme picker and the keys help.
use super::*;

pub(crate) fn draw_themes(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    f.render_widget(Block::new().style(Style::new().bg(t.panel)), area);
    let inner = Rect { x: area.x + 2, y: area.y + 1, width: area.width.saturating_sub(4), height: area.height.saturating_sub(1) };
    let dim = Style::new().fg(t.dim);
    let mut lines = vec![Line::styled("THEME", dim), Line::raw("")];
    for (i, th) in THEMES.iter().enumerate() {
        let sel = i == app.picker.index();
        let mut spans = vec![
            Span::styled(if sel { "› " } else { "  " }, Style::new().fg(t.acc)),
            Span::styled(format!("{:<9}", th.name), Style::new().fg(t.fg)),
            Span::styled(format!("{:<14}", th.blurb), dim),
        ];
        for c in [th.bg, th.fg, th.acc, th.acc2, th.acc3] {
            spans.push(Span::styled("██", Style::new().fg(c)));
            spans.push(Span::raw(" "));
        }
        let mut l = Line::from(spans);
        if sel {
            l = l.style(Style::new().bg(t.sel));
        }
        lines.push(l);
        lines.push(Line::raw(""));
    }
    lines.push(Line::raw(""));
    for s in ["The note changes as you move.", "Your choice is saved in .zendo/."] {
        lines.push(Line::styled(s, dim));
    }
    font_tip(app, fr, t, inner, &mut lines);
    f.render_widget(Paragraph::new(lines), inner);
}

/// Under the themes: the tip while a font is missing or the terminal has no working recipe
/// (FONT-37), and the font list with a working recipe (FONT-34). Keeps the rects of the list.
fn font_tip(app: &App, fr: &mut Cache, t: &Theme, inner: Rect, lines: &mut Vec<Line<'static>>) {
    let tip = &app.font_tip;
    fr.font_items.clear();
    lines.push(Line::raw(""));
    if tip.lacks() {
        let text = "Fonts: run `zendo setup fonts`.";
        lines.extend(markdown::wrap(vec![Span::styled(text, Style::new().fg(t.dim))], inner.width as usize, "", ""));
    }
    if !tip.shows_list() {
        fr.font_button = None;
        return;
    }
    let row = |lines: &Vec<Line>, w: usize| {
        let y = inner.y + lines.len() as u16;
        (y < inner.bottom()).then_some(Rect { x: inner.x, y, width: (w as u16).min(inner.width), height: 1 })
    };
    let button = format!("Font  [ {} ▾ ]", tip.current().unwrap_or("choose"));
    fr.font_button = row(lines, button.width());
    lines.push(Line::styled(button, Style::new().fg(t.acc)));
    let Some(sel) = tip.list() else { return };
    for (i, font) in tip.installed().iter().enumerate() {
        let text = format!("  {} {}", if i == sel { "›" } else { " " }, font.name);
        fr.font_items.extend(row(lines, text.width()));
        let style = if i == sel { Style::new().fg(t.fg).bg(t.sel) } else { Style::new().fg(t.dim) };
        lines.push(Line::styled(text, style));
    }
}

/// The area of the help in `area`: as high as its longest column, one column wide for each 72 chars, at the center.
pub(super) fn help_rect(app: &App, t: &Theme, area: Rect) -> Rect {
    let (cols, footer) = help_parts(app, t, area.height);
    let h = (cols.iter().map(Vec::len).max().unwrap_or(0) + footer.len() + 1) as u16;
    super::layers::centered(area, 72 * cols.len() as u16, h)
}

/// All keys of the pane where the help key was pressed, and the global keys, from the keymap, in
/// groups (PANES-30); under them the keymap file and the version (PANES-31). `r` is the area of
/// its layer.
fn draw_help(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, r: Rect) {
    let (cols, footer) = help_parts(app, t, r.height);
    f.render_widget(Clear, r);
    f.render_widget(Block::new().style(Style::new().bg(t.panel).fg(t.fg)), r);
    let fh = (footer.len() as u16).min(r.height);
    let keys = Rect { y: r.y + 1, height: r.height.saturating_sub(fh + 1), ..r };
    let bottom = Rect { y: r.y + r.height - fh, height: fh, ..r };
    let n = cols.len() as u32;
    let areas = Layout::horizontal((0..n).map(|_| Constraint::Ratio(1, n))).split(keys);
    for (col, a) in cols.into_iter().zip(areas.iter()) {
        let lines: Vec<Line> = col.into_iter().enumerate().map(|(i, row)| row.line(app, t, a.x, a.y + i as u16, &mut fr.key_targets)).collect();
        f.render_widget(Paragraph::new(lines), *a);
    }
    f.render_widget(Paragraph::new(footer), bottom);
}

/// The rows of the help in columns for an area of `height` rows, and its footer.
fn help_parts(app: &App, t: &Theme, height: u16) -> (Vec<Vec<Row>>, Vec<Line<'static>>) {
    use crate::keys::Pane;
    let pane = app.key_help.pane();
    // While the pane `code` applies, its keys come above the keys of the mode (NAV-21).
    let code = matches!(pane, Pane::Read | Pane::Write) && crate::core::app::code_nav::applies(app);
    let mut groups = if code { help_section(t, Pane::Code) } else { Vec::new() };
    // Where the user writes, the keys while text is selected (PANES-39); where a one-line field
    // takes keys: find and search (the global help), the tree filter (TEXT-11).
    let more = [(true, pane), (matches!(pane, Pane::Write | Pane::Chat), Pane::Selected), (matches!(pane, Pane::Global | Pane::Tree), Pane::Field), (pane != Pane::Global, Pane::Global)];
    for (_, each) in more.into_iter().filter(|(on, _)| *on) {
        let mut section = help_section(t, each);
        if !groups.is_empty() {
            section[0].insert(0, Row::Text(Line::raw("")));
        }
        groups.append(&mut section);
    }
    let dim = Style::new().fg(t.dim);
    let package = concat!("zendo ", env!("CARGO_PKG_VERSION"));
    let version = Some(app.machine.version.as_str()).filter(|line| !line.is_empty()).unwrap_or(package);
    let keymap = match app.key_help.file() {
        Some(path) => format!("  keymap: {path}"),
        None => "  keymap: none · start one: zendo keymap > ~/.zendo/keymap.toml".to_string(),
    };
    let footer = vec![Line::raw(""), Line::styled(keymap, dim), Line::styled(format!("  {} · any key closes this", version), dim)];
    let cols = columns(groups, height.saturating_sub(footer.len() as u16 + 1) as usize);
    (cols, footer)
}

/// A row of the help: a heading, or the keys and the help of an action.
enum Row {
    Text(Line<'static>),
    Action(crate::keys::Pane, &'static str),
}

impl Row {
    /// The line at column `x`, row `y`; each key of an action is a target of a click (REKEY-1).
    fn line(self, app: &App, t: &Theme, x: u16, y: u16, targets: &mut Vec<(Rect, crate::core::app::rekey::KeyTarget)>) -> Line<'static> {
        let (pane, name) = match self {
            Row::Text(l) => return l,
            Row::Action(p, n) => (p, n),
        };
        let help = crate::core::app::info::names(app).fill(crate::keys::ACTIONS.iter().find(|a| a.pane == pane && a.name == name).map_or("", |a| a.help));
        let help = if crate::core::app::info::agent_can(app, name) { help } else { format!("{help} (not with {})", crate::core::app::info::agent_label(app)) };
        let mut spans = vec![Span::raw("  ")];
        spans.extend(super::rekey::help_keys(app, t, pane, name, x + 2, y, targets));
        let width: usize = spans.iter().map(|s| s.content.width()).sum();
        spans.push(Span::raw(" ".repeat(18usize.saturating_sub(width))));
        spans.push(Span::styled(help, Style::new().fg(t.dim)));
        Line::from(spans)
    }
}

/// The keys of one pane, a list of rows for each group: the name of the pane, then each group
/// with its heading and its actions.
fn help_section(t: &Theme, pane: crate::keys::Pane) -> Vec<Vec<Row>> {
    let mut groups = vec![vec![Row::Text(Line::styled(format!("  {}", pane.name().to_uppercase()), Style::new().fg(t.acc).add_modifier(Modifier::BOLD)))]];
    let mut seen = std::collections::BTreeSet::new();
    let mut group = None;
    // Two actions with one help (the edges): one row.
    for a in crate::keys::ACTIONS.iter().filter(|a| a.pane == pane && seen.insert(a.help)) {
        if group != Some(a.group) {
            if group.is_some() {
                groups.push(Vec::new());
            }
            groups.last_mut().expect("a group").push(Row::Text(Line::styled(format!("  {}", a.group.name()), Style::new().fg(t.acc2))));
            group = Some(a.group);
        }
        groups.last_mut().expect("a group").push(Row::Action(pane, a.name));
    }
    groups
}

/// The groups in columns of at most `height` lines; a group stays whole in one column.
fn columns<T>(groups: Vec<Vec<T>>, height: usize) -> Vec<Vec<T>> {
    let mut cols: Vec<Vec<T>> = vec![Vec::new()];
    for g in groups {
        if cols.last().is_some_and(|c| !c.is_empty() && c.len() + g.len() > height) {
            cols.push(g);
        } else {
            cols.last_mut().expect("a column").extend(g);
        }
    }
    cols
}

/// The lines of the popup before a file action in a worktree, `width` wide.
fn confirm_lines(app: &App, t: &Theme, width: u16) -> Vec<Line<'static>> {
    let text = crate::core::app::worktree::confirm_text(app).unwrap_or_default();
    markdown::wrap(vec![Span::styled(text, Style::new().fg(t.fg))], width.saturating_sub(4) as usize, "  ", "  ")
}

/// The area of the popup in the middle of `area`: 60 chars wide, as high as its text.
pub(super) fn confirm_rect(app: &App, t: &Theme, area: Rect) -> Rect {
    let w = 60.min(area.width);
    super::layers::centered(area, w, confirm_lines(app, t, w).len() as u16 + 2)
}

/// FILES-37: the popup before a file action in a worktree while the agent of the session answers,
/// in the area `r` of its layer.
fn draw_confirm(f: &mut Frame, app: &App, t: &Theme, r: Rect) {
    let lines = confirm_lines(app, t, r.width);
    f.render_widget(Clear, r);
    let block = Block::bordered().title(" the agent works ").border_style(Style::new().fg(t.acc2)).style(Style::new().bg(t.panel));
    f.render_widget(Paragraph::new(lines).block(block), r);
}

/// The layers of the stack from the bottom up, so the one opened last is on top (OVERLAY-2,
/// LAYOUT-5), each in its area of the layout. The find panel and the help under the float are
/// drawn with the screen behind the float; the help over the float, with the float. The help and
/// the find panel cover what is under them for the mouse (MOUSE-4).
pub(super) fn draw_overlays(f: &mut Frame, app: &App, fr: &mut Cache, lay: &ScreenLayout, pass: super::Pass) {
    use crate::core::app::overlays::Overlay;
    let theme = *crate::core::app::info::theme(app);
    let on_float = |yes: bool| if yes { theme.on_float() } else { theme };
    for &super::Layer { overlay, area: r } in &lay.layers {
        let over_float = app.overlays.over(Overlay::Help, Overlay::Float);
        match overlay {
            Overlay::Find if pass == super::Pass::Screen => {
                fr.cover();
                draw_find(f, app, fr, &theme, r);
            }
            Overlay::Help if over_float == (pass == super::Pass::Front) => {
                fr.cover();
                // The help over the float is in the float too, for the mouse.
                fr.float = lay.float.filter(|_| over_float);
                draw_help(f, app, fr, &on_float(over_float), r);
            }
            Overlay::Find | Overlay::Help => continue,
            // `draw_float` draws the float, with the screen behind it dim, before the layers over it.
            Overlay::Float if pass == super::Pass::Front => {}
            Overlay::Float => continue,
            // The chip window and the popup of a worktree belong to the screen behind a float.
            Overlay::ChipView | Overlay::WorktreeConfirm | Overlay::BasePick | Overlay::Places if pass == super::Pass::Front => continue,
            Overlay::BasePick => super::base_pick::draw_base_pick(f, app, fr, &theme, r),
            Overlay::Places => super::code_places::draw_places(f, app, fr, &theme, r),
            Overlay::ChipView => draw_chip_view(f, app, fr, &theme, r),
            Overlay::WorktreeConfirm => draw_confirm(f, app, &theme, r),
            // The status bar draws the question of a file action in its line.
            Overlay::FilePrompt => {}
            Overlay::Conflict => (fr.conflict_answers, fr.conflict_explain) = super::conflict::draw_conflict(f, app, &theme, r),
            Overlay::MusicQuestion => fr.music_answers = question(f, &theme, r, " lofi music ", &music_question(app), answers(app, "keep on", "turn off")),
            Overlay::WatchLimit => fr.watch_limit_answers = super::watch_limit::draw_watch_limit(f, app, &theme, r),
            Overlay::Tips => super::tips::draw_tips(f, app, fr, &theme, r),
            Overlay::CodexTrust => fr.codex_answers = super::codex_trust::draw(f, app, &theme, r),
            Overlay::RecipeQuestion => fr.recipe_answers = question(f, &theme, r, " font ", &recipe_question(app), answers(app, "yes", "no")),
            Overlay::KeyFloat => super::rekey::draw_key_float(f, app, fr, &theme, r),
            // The question about the text of the float has the colors of the float.
            Overlay::ExternalQuestion => {
                let t = on_float(app.docs.writer().seen(pass).float().is_some());
                fr.external_answers = question(f, &t, r, " external change ", &crate::core::app::external_question(app), answers(app, "undo it", "keep it"));
            }
        }
        fr.layers.push((overlay, r));
    }
}

/// The question of the first start, over the screen while the music plays: keep the lofi music on
/// at each start, or turn it off (LOFI-12). Its two answers take a click.
/// It names the key of the music from the keymap (KEYMAP-11).
pub(super) fn music_question(app: &App) -> String {
    let stops = app.keys.key(crate::keys::Pane::Global, "music").map_or("The [music] button stops and starts".to_string(), |key| format!("The [music] button and {key} stop and start"));
    format!("zendo plays calm lofi music that it makes itself. Keep it on at each start? {stops} it any time.")
}

/// The question of the font recipe after the upgrade of the top bar (CMD-31).
pub(super) fn recipe_question(_app: &App) -> String {
    "zendo cannot set the font of this terminal yet. Run `zendo setup fonts` in F5, where an agent finds how?".to_string()
}

/// The two answers of a question, each with its key of the keymap (KEYMAP-11).
pub(super) fn answers(app: &App, yes: &str, no: &str) -> (String, String) {
    let answer = |text: &str, action| format!("[ {text}{} ]", app.keys.key(crate::keys::Pane::Question, action).map(|key| format!(" · {key}")).unwrap_or_default());
    (answer(yes, "yes"), answer(no, "no"))
}

/// The lines of a question with two answers, `width` wide.
fn question_lines(t: &Theme, width: u16, text: &str, (yes, no): (&str, &str)) -> Vec<Line<'static>> {
    let mut lines = markdown::wrap(vec![Span::styled(text.to_string(), Style::new().fg(t.fg))], width.saturating_sub(4) as usize, "  ", "  ");
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![Span::raw("  "), Span::styled(yes.to_string(), Style::new().fg(t.ext.doc)), Span::raw("   "), Span::styled(no.to_string(), Style::new().fg(t.dim))]));
    lines
}

/// The area of a question in the middle of `area`: 58 chars wide, as high as its text.
pub(super) fn question_rect(t: &Theme, area: Rect, text: &str) -> Rect {
    let w = 58.min(area.width);
    let rows = question_lines(t, w, text, ("", "")).len() as u16;
    super::layers::centered(area, w, rows + 2)
}

/// A question with two answers in the area `r` of its layer; the rects of the answers, when the
/// whole float fits.
fn question(f: &mut Frame, t: &Theme, r: Rect, title: &str, text: &str, (yes, no): (String, String)) -> Option<(Rect, Rect)> {
    let (yes, no) = (yes.as_str(), no.as_str());
    let lines = question_lines(t, r.width, text, (yes, no));
    let (w, h, rows) = (r.width, r.height, lines.len() as u16);
    f.render_widget(Clear, r);
    let block = Block::bordered().title(title.to_string()).border_style(Style::new().fg(t.ext.doc)).style(Style::new().bg(t.panel));
    f.render_widget(Paragraph::new(lines).block(block), r);
    // On a screen too small for the whole float, the answers take keys only: no rect points at a
    // line that is not drawn.
    let fits = h == rows + 2 && w as usize >= yes.width() + no.width() + 7;
    let (y, x) = (r.bottom().saturating_sub(2), r.x + 3);
    let button = |x: u16, s: &str| Rect { x, y, width: s.width() as u16, height: 1 };
    fits.then(|| (button(x, yes), button(x + yes.width() as u16 + 3, no)))
}
