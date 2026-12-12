//! The find panel: the query field, the list, and the preview of the selected file beside the list,
//! or under it in a narrow panel (FIND-3, FIND-5, FIND-10, FIND-13); the Symbols tab has its own
//! query line and rows (`find_symbols.rs`); the query line of the other modes is `find_query.rs`.
use super::*;
use crate::core::app::{FindItem, FindMode};
pub(crate) use super::find_query::draw_regex_button;

/// A panel narrower than this shows the preview under the list (FIND-13).
const SIDE_BY_SIDE: u16 = 100;

/// The area of the panel in the main area: at most 160 chars wide, at the center.
pub(super) fn find_rect(main: Rect) -> Rect {
    let w = main.width.saturating_sub(4).min(160);
    Rect { x: main.x + (main.width - w) / 2, width: w, ..main }
}

/// The width of the list beside the preview, in a panel of `w` columns.
fn list_width(w: u16) -> u16 {
    (w * 9 / 20).max(40)
}

/// The text column of the preview in its area.
fn preview_column(app: &App, area: Rect) -> Rect {
    Rect { x: area.x + 2, width: area.width.saturating_sub(4).min(crate::core::app::info::column_width(app)), ..area }
}

/// The width of the text of the preview, and the most rows that it has, from the model alone:
/// the command of the preview renders the rows of that screen (LAYOUT-2, BUDGET-1).
pub(crate) fn find_preview_size(app: &App, pass: Pass) -> (usize, usize) {
    let lay = layout(app, pass);
    let col = lay.layers.iter().find(|layer| layer.overlay == crate::core::app::overlays::Overlay::Find).map_or_else(|| find_rect(lay.main()), |layer| layer.area);
    let width = if col.width >= SIDE_BY_SIDE { col.width.saturating_sub(list_width(col.width) + 2) } else { col.width };
    let text = preview_column(app, Rect { width, height: col.height.saturating_sub(5), ..col });
    (usize::from(text.width), usize::from(text.height))
}

/// The rows of the list on the screen, from the model alone: beside the preview, the height of the
/// body; under it, half of it, as `draw_find` lays it at most.
pub(crate) fn find_list_rows(app: &App, pass: Pass) -> usize {
    let lay = layout(app, pass);
    let col = lay.layers.iter().find(|layer| layer.overlay == crate::core::app::overlays::Overlay::Find).map_or_else(|| find_rect(lay.main()), |layer| layer.area);
    let body = col.height.saturating_sub(5);
    usize::from(if col.width >= SIDE_BY_SIDE { body } else { (body / 2).max(1) })
}

/// The panel in the area `col` of its layer.
pub(crate) fn draw_find(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, col: Rect) {
    let pass = fr.pass;
    let w = col.width;
    draw_modes(f, app, t, Rect { height: 1, ..col });
    let boxr = Rect { y: col.y + 1, height: 3, ..col };
    f.render_widget(Block::new().style(Style::new().bg(t.panel)), boxr);
    let body = Rect { y: col.y + 5, height: col.height.saturating_sub(5), ..col };
    if super::find_symbols::shows(app) {
        fr.find_deps = super::find_symbols::draw_query_line(f, app, t, boxr);
    } else {
        super::find_query::draw_query_line(f, app, fr, t, boxr);
    }
    let (list, preview) = if w >= SIDE_BY_SIDE {
        let lw = list_width(w);
        (Rect { width: lw, ..body }, Rect { x: body.x + lw + 2, width: w.saturating_sub(lw + 2), ..body })
    } else {
        // A low screen gives the list at least its first row (LAYOUT-1).
        let lh = (list_lines(app, t, w, fr.now()).len() as u16).min(body.height / 2).max(1);
        (Rect { height: lh, ..body }, Rect { y: body.y + lh + 1, height: body.height.saturating_sub(lh + 1), ..body })
    };
    draw_list(f, app, fr, t, list);
    draw_preview(f, app, (pass, fr.decor()), t, preview);
}

/// The modes after the key hint `tab`, in the colors of the session buttons; the number of results
/// of each mode, or `…` while the search runs, with `+` when a limit left out matches (FIND-25,
/// FIND-26, FIND-43, FIND-63). The Symbols tab stands before All while code opened the panel, with
/// the number of its rows (NAV-29, NAV-30).
fn draw_modes(f: &mut Frame, app: &App, t: &Theme, row: Rect) {
    let find = app.docs.files().find();
    let mut spans = vec![Span::styled(format!("  {}  ", app.keys.first(crate::keys::Pane::List, "next_mode")), Style::new().fg(t.dim))];
    for m in FindMode::order(find.symbols().is_some()) {
        let tail = match (*m, find.symbols(), FindMode::ALL.iter().position(|a| a == m)) {
            (FindMode::Symbols, Some(tab), _) if tab.waits() => " …".into(),
            (FindMode::Symbols, Some(tab), _) => format!(" {}", tab.rows().len()),
            _ if find.query().trim().is_empty() || find.query().starts_with('?') => String::new(),
            _ if find.running() => " …".into(),
            (_, _, Some(i)) => format!(" {}{}", find.counts()[i], if find.cut()[i] { "+" } else { "" }),
            (_, _, None) => String::new(),
        };
        let bg = if *m == find.mode() { t.acc } else { t.acc2 };
        spans.push(Span::styled(format!(" {}{tail} ", m.name()), Style::new().bg(bg).fg(t.bg).add_modifier(Modifier::BOLD)));
        spans.push(Span::raw(" "));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), row);
}

/// The rows of the list, each row of a result with its index: each file, and under a match in the
/// text its lines; the last row that searches more (FIND-63, FIND-65); in the Symbols tab, its
/// symbols.
fn list_lines(app: &App, t: &Theme, w: u16, now: crate::core::app::At) -> Vec<(Line<'static>, Option<usize>)> {
    if super::find_symbols::shows(app) {
        return super::find_symbols::lines(app, t, w);
    }
    let find = app.docs.files().find();
    let mut lines = Vec::new();
    for (i, item) in find.items().iter().enumerate() {
        lines.push((item_row(app, t, item, i == find.sel(), w as usize, now), Some(i)));
        lines.extend(item.snippets.iter().map(|s| (snippet_line(s, t), None)));
    }
    if find.more() {
        let sel = find.on_more();
        // In rank the row switches to dir (FIND-63); in dir it adds the next page (FIND-65).
        let rank = find.order() == crate::docs::find_rules::Order::Rank;
        let text = format!("{} to search more{}", app.keys.first(crate::keys::Pane::List, "open"), if rank { " in directory order" } else { "" });
        let line = Line::from(vec![Span::styled(if sel { "  › " } else { "    " }, Style::new().fg(t.acc)), Span::styled(text, Style::new().fg(t.dim))]);
        lines.push((if sel { line.style(Style::new().bg(t.sel)) } else { line }, Some(find.items().len())));
    }
    lines
}

/// A line with a match, the match in the accent color.
fn snippet_line(s: &crate::docs::grep::Snippet, t: &Theme) -> Line<'static> {
    let dim = Style::new().fg(t.dim);
    let mut spans = vec![Span::raw("      ")];
    let mut at = 0;
    for &(a, b) in &s.hits {
        if a < at || b > s.text.len() {
            continue;
        }
        spans.push(Span::styled(s.text[at..a].to_string(), dim));
        spans.push(Span::styled(s.text[a..b].to_string(), Style::new().fg(t.acc).add_modifier(Modifier::BOLD)));
        at = b;
    }
    spans.push(Span::styled(s.text[at..].to_string(), dim));
    Line::from(spans)
}

/// A row: the title, the path with its match marked in dir, and when the user opened the file
/// (FIND-5, FIND-68).
fn item_row(app: &App, t: &Theme, item: &FindItem, sel: bool, w: usize, now: crate::core::app::At) -> Line<'static> {
    let path = crate::core::app::info::rel(app, &item.path);
    let when = item.at.map(|at| when_label(at, now.today())).unwrap_or_default();
    let pad = w.saturating_sub(item.title.width() + path.width() + when.width() + 8);
    let mut line = vec![
        Span::styled(if sel { "  › " } else { "    " }, Style::new().fg(t.acc)),
        Span::styled(item.title.clone(), Style::new().fg(t.fg).add_modifier(Modifier::BOLD)),
        Span::raw("  "),
    ];
    line.extend(path_spans(&path, &item.path_hits, t));
    line.extend([Span::raw(" ".repeat(pad)), Span::styled(when, Style::new().fg(t.dim))]);
    let line = Line::from(line);
    if sel { line.style(Style::new().bg(t.sel)) } else { line }
}

/// The path, dim, with the byte ranges `hits` in the accent color (FIND-68).
fn path_spans(path: &str, hits: &[(usize, usize)], t: &Theme) -> Vec<Span<'static>> {
    let (dim, mark) = (Style::new().fg(t.dim), Style::new().fg(t.acc).add_modifier(Modifier::BOLD));
    let mut spans = Vec::new();
    let mut at = 0;
    for &(a, b) in hits.iter().filter(|(a, b)| a < b && *b <= path.len() && path.is_char_boundary(*a) && path.is_char_boundary(*b)) {
        if a < at {
            continue;
        }
        spans.push(Span::styled(path[at..a].to_string(), dim));
        spans.push(Span::styled(path[a..b].to_string(), mark));
        at = b;
    }
    spans.push(Span::styled(path[at..].to_string(), dim));
    spans
}

/// The time today, the day this week, the date before.
fn when_label(at: chrono::DateTime<Local>, today: chrono::NaiveDate) -> String {
    let days = (today - at.date_naive()).num_days();
    let fmt = match days {
        0 => "%H:%M",
        1..=6 => "%a",
        _ => "%-d %b",
    };
    at.format(fmt).to_string()
}

/// The list around the selection; each item row takes a click, and the list the wheel.
fn draw_list(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let mut lines = list_lines(app, t, area.width, fr.now());
    fr.find_list = Some(area);
    if lines.iter().all(|(_, item)| item.is_none()) {
        let empty = match app.docs.files().find().query().is_empty() {
            _ if super::find_symbols::shows(app) => super::find_symbols::empty(app),
            true => "No recent files yet.",
            false => "Nothing found.",
        };
        lines.push((Line::styled(format!("    {empty}"), Style::new().fg(t.dim)), None));
    }
    let sel = app.docs.files().find().sel();
    let at = lines.iter().position(|(_, item)| *item == Some(sel)).unwrap_or(0);
    let skip = (at + 1).saturating_sub(area.height as usize);
    let shown: Vec<(Line<'static>, Option<usize>)> = lines.into_iter().skip(skip).take(usize::from(area.height)).collect();
    for (y, item) in shown.iter().enumerate().filter_map(|(y, (_, item))| item.map(|i| (y, i))) {
        fr.find_rows.push((Rect { y: area.y + y as u16, height: 1, ..area }, item));
    }
    f.render_widget(Paragraph::new(shown.into_iter().map(|(l, _)| l).collect::<Vec<_>>()), area);
}

/// The selected file as read mode shows it; a match in the text near the top, marked (FIND-3,
/// FIND-10). The rows come from the blocks that the command of the preview rendered around the
/// match: the view colors the rows of its window and renders no file (MODEL-7, BUDGET-1).
fn draw_preview(f: &mut Frame, app: &App, (pass, decor): (Pass, &crate::text::decor::Decor), t: &Theme, area: Rect) {
    let find = app.docs.files().find();
    let (Some(note), Some((kept, _))) = (find.preview(), find.preview_rows()) else { return };
    let (inner, width) = (preview_column(app, area), kept.width());
    let height = usize::from(inner.height);
    let head = note_head(app, pass, note, width, t, title_rows(&note.title, width, t));
    let line = find.items().get(find.sel()).and_then(|i| i.snippets.first()).map(|s| s.line);
    let row = line.filter(|l| *l < kept.line_count()).map(|l| head.len() + kept.row_of_line(l));
    // The match near the top, when it is not on the screen from the top of the file.
    let top = row.filter(|r| r + 3 > height).map_or(0, |r| r.saturating_sub(2));
    let shown = read_window::window(&ReadOf { kept, head: &head, scroll: top, height, word_limit: 0, decor }, t);
    let mut lines: Vec<Line<'static>> = shown.lines.iter().skip(top.saturating_sub(shown.first)).take(height).cloned().collect();
    if let Some(r) = row.and_then(|r| r.checked_sub(top)).filter(|r| *r < lines.len()) {
        let mark = delta::mix(t.bg, t.acc2, 0.42);
        // The place of a symbol shows on its whole line: a code file has no match to mark.
        let found = find.mark().filter(|_| !super::find_symbols::shows(app));
        lines[r] = match match_cols(&lines[r], found) {
            Some((a, b)) => paint(lines[r].clone(), a, b, mark),
            None => tint(lines[r].clone(), cursor_line(t), usize::from(inner.width)),
        };
    }
    f.render_widget(Paragraph::new(lines), inner);
}

/// The columns of the first match in a row, without regard to letter case.
fn match_cols(l: &Line, mark: Option<&regex::Regex>) -> Option<(usize, usize)> {
    let text: String = l.spans.iter().map(|s| s.content.as_ref()).collect();
    let m = mark?.find(&text).filter(|m| !m.is_empty())?;
    let a = text[..m.start()].chars().count();
    Some((a, a + m.as_str().chars().count()))
}
