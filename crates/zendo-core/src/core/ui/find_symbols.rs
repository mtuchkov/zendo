//! The Symbols tab of the find panel (NAV-29, NAV-35, NAV-37): the query line that names what code
//! asked or takes the query, the button `[deps]`, and the rows of the symbols: the letter of the
//! kind, the name, the container or the calling function, and the place.
use super::{App, Frame, Line, Modifier, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr};
use crate::core::app::code_nav::search;
use crate::core::app::info;
use crate::core::app::query;
use crate::core::shared::lsp::client::Symbol;

/// The panel shows its Symbols tab.
pub(super) fn shows(app: &App) -> bool {
    query::docs(app).find_view().symbols
}

/// The query line of the tab: what code asked, as `uses of Store`, or the field of the query of
/// the symbols of the project with `[deps]` at its end, whose area it returns (NAV-29, NAV-37).
pub(super) fn draw_query_line(f: &mut Frame, app: &App, t: &Theme, boxr: Rect) -> Option<Rect> {
    let find = query::docs(app).find_view();
    let tab = find.tab?;
    if let Some(title) = tab.title {
        let line = Line::from(vec![
            Span::styled("  ", Style::new()),
            Span::styled(
                title.to_string(),
                Style::new().fg(t.fg).add_modifier(Modifier::BOLD),
            ),
        ]);
        f.render_widget(
            Paragraph::new(line),
            Rect {
                y: boxr.y + 1,
                height: 1,
                ..boxr
            },
        );
        return None;
    }
    let q = find.query;
    let hint = if q.is_empty() {
        "the name of a symbol"
    } else {
        ""
    };
    super::field::draw_query(
        f,
        t,
        Rect {
            width: boxr.width.saturating_sub(8),
            ..boxr
        },
        q,
        Span::styled(hint, Style::new().fg(t.dim)),
    );
    let (fg, on) = if tab.deps {
        (t.acc, Modifier::BOLD)
    } else {
        (t.dim, Modifier::empty())
    };
    let r = Rect {
        x: boxr.right().saturating_sub(8),
        y: boxr.y + 1,
        width: 6,
        height: 1,
    };
    f.render_widget(
        Paragraph::new(Line::styled("[deps]", Style::new().fg(fg).add_modifier(on))),
        r,
    );
    Some(r)
}

/// The rows of the tab, each with the index of its symbol: first, while the server is in its first
/// indexing, a line that says so (NAV-35).
pub(super) fn lines(app: &App, t: &Theme, w: u16) -> Vec<(Line<'static>, Option<usize>)> {
    let find = query::docs(app).find_view();
    let reading = search::indexing(app).map(|name| {
        (
            Line::styled(
                format!("    {name} reads the code: the list can miss symbols"),
                Style::new().fg(t.dim),
            ),
            None,
        )
    });
    let rows = find
        .tab
        .into_iter()
        .flat_map(|tab| tab.rows.iter().enumerate());
    reading
        .into_iter()
        .chain(rows.map(|(i, row)| {
            (
                row_line(app, t, row, i == find.sel, usize::from(w)),
                Some(i),
            )
        }))
        .collect()
}

/// A row: the letter of the kind, the name, the container or the calling function, and the place
/// from 1, such as `S  Store  zendo::docs  src/docs/store.rs:12` (NAV-29).
fn row_line(app: &App, t: &Theme, row: &Symbol, sel: bool, w: usize) -> Line<'static> {
    let place = format!("{}:{}", info::rel(app, &row.place.path), row.place.line + 1);
    let used = row.name.width() + row.container.width() + place.width() + 11;
    let container: String = if used > w {
        row.container
            .chars()
            .take(row.container.width().saturating_sub(used - w))
            .collect()
    } else {
        row.container.clone()
    };
    let pad = w.saturating_sub(row.name.width() + container.width() + place.width() + 11);
    let line = Line::from(vec![
        Span::styled(if sel { "  › " } else { "    " }, Style::new().fg(t.acc)),
        Span::styled(
            format!("{}  ", row.kind),
            Style::new().fg(t.acc2).add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            row.name.clone(),
            Style::new().fg(t.fg).add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("  {container}"), Style::new().fg(t.dim)),
        Span::raw(" ".repeat(pad + 2)),
        Span::styled(place, Style::new().fg(t.dim)),
    ]);
    if sel {
        line.style(Style::new().bg(t.sel))
    } else {
        line
    }
}

/// What the list of the tab says when it has no row.
pub(super) fn empty(app: &App) -> &'static str {
    let find = query::docs(app).find_view();
    match find.tab {
        Some(tab) if tab.title.is_none() && find.query.trim().is_empty() => {
            "Type the name of a symbol."
        }
        Some(tab) if tab.waits => "Searching…",
        _ => "Nothing found.",
    }
}
