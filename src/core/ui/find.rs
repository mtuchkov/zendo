//! The find panel: the query field, the list, and the preview of the selected file beside the list,
//! or under it in a narrow panel (FIND-3, FIND-5, FIND-10, FIND-13).
use super::*;
use crate::core::app::{FindItem, FindMode};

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

/// The panel in the area `col` of its layer.
pub(crate) fn draw_find(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, col: Rect) {
    let pass = fr.pass;
    let w = col.width;
    draw_modes(f, app, t, Rect { height: 1, ..col });
    let boxr = Rect { y: col.y + 1, height: 3, ..col };
    f.render_widget(Block::new().style(Style::new().bg(t.panel)), boxr);
    let q = app.docs.files().find().query().clone();
    let hint = match q.chars().next() {
        None => "recent files".to_string(),
        Some('?') if app.docs.files().find().mode() == FindMode::Notes => format!("{}asks {}", app.keys.hint(crate::keys::Pane::List, "open", " "), crate::core::app::info::names(app).agent),
        Some('?') => format!("? asks {} in Notes", crate::core::app::info::names(app).agent),
        Some(_) => String::new(),
    };
    // The hint ends before `[.*]` and the order button at the end of the line.
    let (regex, order) = buttons_fit(boxr.width);
    let room = if order { REGEX + ORDER } else if regex { REGEX } else { 0 };
    super::field::draw_query(f, t, Rect { width: boxr.width.saturating_sub(room), ..boxr }, &q, Span::styled(hint, Style::new().fg(t.dim)));
    let row = Rect { y: boxr.y + 1, height: 1, ..boxr };
    draw_buttons(f, app, fr, t, row);
    let body = Rect { y: col.y + 5, height: col.height.saturating_sub(5), ..col };
    let (list, preview) = if w >= SIDE_BY_SIDE {
        let lw = list_width(w);
        (Rect { width: lw, ..body }, Rect { x: body.x + lw + 2, width: w.saturating_sub(lw + 2), ..body })
    } else {
        // A low screen gives the list at least its first row (LAYOUT-1).
        let lh = (list_lines(app, t, w, fr.now()).len() as u16).min(body.height / 2).max(1);
        (Rect { height: lh, ..body }, Rect { y: body.y + lh + 1, height: body.height.saturating_sub(lh + 1), ..body })
    };
    draw_list(f, app, t, list, fr.now());
    draw_preview(f, app, (pass, fr.decor()), t, preview);
}

/// `[.*]` at the right end of a query line: the accent color while on, the error color for an
/// expression that does not compile (FIND-44, FIND-46, FILES-67). Returns its area, for the mouse.
pub(crate) fn draw_regex_button(f: &mut Frame, on: bool, bad: bool, t: &Theme, row: Rect) -> Rect {
    let fg = if bad { t.del } else if on { t.acc } else { t.dim };
    let style = Style::new().fg(fg).add_modifier(if on { Modifier::BOLD } else { Modifier::empty() });
    let r = Rect { x: row.right().saturating_sub(6), width: 4, ..row }.intersection(row);
    f.render_widget(Paragraph::new(Line::styled("[.*]", style)), r);
    r
}

/// The columns of the order button and the space before it.
const ORDER: u16 = 7;

/// The columns of the prompt `  / ` at the start of the query line, and of `[.*]` at its end.
const PROMPT: u16 = 4;
const REGEX: u16 = 6;

/// Whether a query line of `width` columns has room for `[.*]`, and for the order button too, after
/// the prompt (FIND-13).
fn buttons_fit(width: u16) -> (bool, bool) {
    (width >= PROMPT + REGEX, width >= PROMPT + REGEX + ORDER)
}

/// `[.*]` and the order button at the end of the query line `row`, after the prompt: a line without
/// room for both has no order button, and one without room for `[.*]` has none (FIND-13, FIND-59).
fn draw_buttons(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, row: Rect) {
    let find = app.docs.files().find();
    let (regex, order) = buttons_fit(row.width);
    let before = Rect { width: row.width.saturating_sub(if order { ORDER } else { 0 }), ..row };
    fr.find_regex = regex.then(|| draw_regex_button(f, find.regex(), find.bad_regex(), t, before));
    fr.find_order = order.then(|| draw_order_button(f, find.order(), t, row));
}

/// The order button after `[.*]`: `[rank]` or `[dir]` (FIND-59). Returns its area, for the mouse.
fn draw_order_button(f: &mut Frame, order: crate::docs::find_rules::Order, t: &Theme, row: Rect) -> Rect {
    let label = format!("[{}]", order.name());
    let r = Rect { x: row.right().saturating_sub(ORDER + 1), width: label.width() as u16, ..row }.intersection(row);
    f.render_widget(Paragraph::new(Line::styled(label, Style::new().fg(t.acc2).add_modifier(Modifier::BOLD))), r);
    r
}

/// The modes after the key hint `tab`, in the colors of the session buttons; the number of results
/// of each mode, or `…` while the search runs, with `+` when a limit left out matches (FIND-25,
/// FIND-26, FIND-43, FIND-63).
fn draw_modes(f: &mut Frame, app: &App, t: &Theme, row: Rect) {
    let find = app.docs.files().find();
    let mut spans = vec![Span::styled(format!("  {}  ", app.keys.first(crate::keys::Pane::List, "next_mode")), Style::new().fg(t.dim))];
    for (i, m) in FindMode::ALL.iter().enumerate() {
        let tail = if find.query().trim().is_empty() || find.query().starts_with('?') {
            String::new()
        } else if find.running() {
            " …".into()
        } else {
            format!(" {}{}", find.counts()[i], if find.cut()[i] { "+" } else { "" })
        };
        let bg = if *m == find.mode() { t.acc } else { t.acc2 };
        spans.push(Span::styled(format!(" {}{tail} ", m.name()), Style::new().bg(bg).fg(t.bg).add_modifier(Modifier::BOLD)));
        spans.push(Span::raw(" "));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), row);
}

/// The rows of the list: each file, and under a match in the text its lines; the last row that
/// searches more (FIND-63, FIND-65); the row of the selection.
fn list_lines(app: &App, t: &Theme, w: u16, now: crate::core::app::At) -> Vec<(Line<'static>, bool)> {
    let find = app.docs.files().find();
    let mut lines = Vec::new();
    for (i, item) in find.items().iter().enumerate() {
        let sel = i == find.sel();
        lines.push((item_row(app, t, item, sel, w as usize, now), sel));
        for s in &item.snippets {
            lines.push((snippet_line(s, t), false));
        }
    }
    if find.more() {
        let sel = find.on_more();
        // In rank the row switches to dir (FIND-63); in dir it adds the next page (FIND-65).
        let rank = find.order() == crate::docs::find_rules::Order::Rank;
        let text = format!("{} to search more{}", app.keys.first(crate::keys::Pane::List, "open"), if rank { " in directory order" } else { "" });
        let line = Line::from(vec![Span::styled(if sel { "  › " } else { "    " }, Style::new().fg(t.acc)), Span::styled(text, Style::new().fg(t.dim))]);
        lines.push((if sel { line.style(Style::new().bg(t.sel)) } else { line }, sel));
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
    line.extend([
        Span::raw(" ".repeat(pad)),
        Span::styled(when, Style::new().fg(t.dim)),
    ]);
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

fn draw_list(f: &mut Frame, app: &App, t: &Theme, area: Rect, now: crate::core::app::At) {
    let lines = list_lines(app, t, area.width, now);
    if lines.is_empty() {
        let empty = if app.docs.files().find().query().is_empty() { "No recent files yet." } else { "Nothing found." };
        f.render_widget(Paragraph::new(Line::styled(format!("    {empty}"), Style::new().fg(t.dim))), area);
        return;
    }
    let sel = lines.iter().position(|(_, s)| *s).unwrap_or(0);
    let skip = (sel + 1).saturating_sub(area.height as usize);
    f.render_widget(Paragraph::new(lines.into_iter().skip(skip).map(|(l, _)| l).collect::<Vec<_>>()), area);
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
        lines[r] = match match_cols(&lines[r], find.mark()) {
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
