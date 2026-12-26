//! The query line of the find panel in the modes that search the text: the field, its hint, `[.*]`
//! and the order button at its end (FIND-13, FIND-44, FIND-59).
use super::{
    App, Cache, Frame, Line, Modifier, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr,
};
use crate::core::app::info;
use crate::core::app::query;
use crate::keys::Pane;

/// The columns of the order button and the space before it.
const ORDER: u16 = 7;

/// The columns of the prompt `  / ` at the start of the query line, and of `[.*]` at its end.
const PROMPT: u16 = 4;
const REGEX: u16 = 6;

/// The query line in the box `boxr`: the field, its hint, and the buttons at its end.
pub(super) fn draw_query_line(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, boxr: Rect) {
    let find = query::docs(app).find_view();
    let q = find.query;
    let hint = match q.chars().next() {
        None => "recent files".to_string(),
        Some('?') if find.notes => format!(
            "{}asks {}",
            query::key_hint(app, Pane::List, "open", " "),
            info::names(app).agent
        ),
        Some('?') => format!("? asks {} in Notes", info::names(app).agent),
        Some(_) => String::new(),
    };
    // The hint ends before `[.*]` and the order button at the end of the line.
    let (regex, order) = buttons_fit(boxr.width);
    let room = if order {
        REGEX + ORDER
    } else if regex {
        REGEX
    } else {
        0
    };
    super::field::draw_query(
        f,
        t,
        Rect {
            width: boxr.width.saturating_sub(room),
            ..boxr
        },
        q,
        Span::styled(hint, Style::new().fg(t.dim)),
    );
    let row = Rect {
        y: boxr.y + 1,
        height: 1,
        ..boxr
    };
    draw_buttons(f, app, fr, t, row);
}

/// `[.*]` at the right end of a query line: the accent color while on, the error color for an
/// expression that does not compile (FIND-44, FIND-46, FILES-67). Returns its area, for the mouse.
pub(in crate::core) fn draw_regex_button(
    f: &mut Frame,
    on: bool,
    bad: bool,
    t: &Theme,
    row: Rect,
) -> Rect {
    let fg = if bad {
        t.del
    } else if on {
        t.acc
    } else {
        t.dim
    };
    let style = Style::new().fg(fg).add_modifier(if on {
        Modifier::BOLD
    } else {
        Modifier::empty()
    });
    let r = Rect {
        x: row.right().saturating_sub(6),
        width: 4,
        ..row
    }
    .intersection(row);
    f.render_widget(Paragraph::new(Line::styled("[.*]", style)), r);
    r
}

/// Whether a query line of `width` columns has room for `[.*]`, and for the order button too, after
/// the prompt (FIND-13).
fn buttons_fit(width: u16) -> (bool, bool) {
    (width >= PROMPT + REGEX, width >= PROMPT + REGEX + ORDER)
}

/// `[.*]` and the order button at the end of the query line `row`, after the prompt: a line without
/// room for both has no order button, and one without room for `[.*]` has none (FIND-13, FIND-59).
fn draw_buttons(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, row: Rect) {
    let find = query::docs(app).find_view();
    let (regex, order) = buttons_fit(row.width);
    let before = Rect {
        width: row.width.saturating_sub(if order { ORDER } else { 0 }),
        ..row
    };
    fr.find_regex = regex.then(|| draw_regex_button(f, find.regex, find.bad_regex, t, before));
    fr.find_order = order.then(|| draw_order_button(f, find.order, t, row));
}

/// The order button after `[.*]`: `[rank]` or `[dir]` (FIND-59). Returns its area, for the mouse.
fn draw_order_button(f: &mut Frame, order: &str, t: &Theme, row: Rect) -> Rect {
    let label = format!("[{order}]");
    let r = Rect {
        x: row.right().saturating_sub(ORDER + 1),
        width: label.width() as u16,
        ..row
    }
    .intersection(row);
    f.render_widget(
        Paragraph::new(Line::styled(
            label,
            Style::new().fg(t.acc2).add_modifier(Modifier::BOLD),
        )),
        r,
    );
    r
}
