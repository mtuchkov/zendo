//! The base window of the worktree changed view (FILES-91 to FILES-95, FILES-99): a field, the
//! local branches that match it, and the question of a fetch or what went wrong, wrapped to the
//! width of the window.
use super::{App, Block, Cache, Clear, Frame, Line, Paragraph, Rect, Span, Style, Theme, markdown};
use crate::core::app::info;
use crate::core::docs::base_pick::{Stage, Window};

/// The rows of branches that the window shows at most.
const ROWS: usize = 12;
/// The width of the window, and of its text inside the border.
const WIDTH: u16 = 56;
const INNER: usize = WIDTH as usize - 2;

/// A line under the field: its text, and the index of its branch among the rows.
type BodyLine = (String, Option<usize>);

/// The lines of a text, word-wrapped to the width of the window.
fn wrapped(text: &str) -> Vec<BodyLine> {
    markdown::wrap(vec![Span::raw(text.to_string())], INNER, "", "")
        .into_iter()
        .map(|l| (l.to_string(), None))
        .collect()
}

/// The lines under the field: why the branches did not come, in every stage; then the branches
/// around the selection, so that it shows, or the line of the stage, wrapped (FILES-92, FILES-95).
pub(super) fn body(w: &Window) -> Vec<BodyLine> {
    let note = w.note().map(wrapped).unwrap_or_default();
    let rows = w.rows();
    let empty = rows.is_empty() && w.field().is_empty();
    let rest = match w.stage() {
        Stage::Pick if w.loading() => wrapped("reading the branches…"),
        Stage::Pick if empty && note.is_empty() => wrapped("no local branches"),
        Stage::Pick if empty => Vec::new(),
        Stage::Pick if rows.is_empty() => wrapped(&format!(
            "enter: {} (not a local branch)",
            w.field().text().trim()
        )),
        Stage::Pick => {
            let top = w.selected().saturating_sub(ROWS - 1);
            rows.iter()
                .enumerate()
                .skip(top)
                .take(ROWS)
                .map(|(i, r)| (r.to_string(), Some(i)))
                .collect()
        }
        Stage::Wait { name, fetch: false } => wrapped(&format!("git reads {name}…")),
        Stage::Wait { name, fetch: true } => wrapped(&format!("git fetches {name} from origin…")),
        Stage::Ask(name) => [
            format!("{name} is not a local branch."),
            "Fetch it from origin? y / n".into(),
        ]
        .iter()
        .flat_map(|t| wrapped(t))
        .collect(),
        Stage::Failed(e) => [e.as_str(), "esc closes · any key goes back"]
            .iter()
            .flat_map(|t| wrapped(t))
            .collect(),
    };
    note.into_iter().chain(rest).collect()
}

/// The area of the window at the center of `area`: the field, a line, and its wrapped body.
pub(super) fn base_pick_rect(app: &App, area: Rect) -> Rect {
    let rows = info::base_pick(app)
        .window()
        .map_or(1, |w| body(w).len().max(1));
    super::layers::centered(area, WIDTH, rows as u16 + 4)
}

/// The window in its area `r`; the rows of branches take a click (FILES-92).
pub(super) fn draw_base_pick(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, r: Rect) {
    let Some(w) = info::base_pick(app).window() else {
        return;
    };
    f.render_widget(Clear, r);
    let place = if w.dir().as_os_str().is_empty() {
        "main checkout".to_string()
    } else {
        w.dir().display().to_string()
    };
    let block = Block::bordered()
        .title(format!(" base of worktree Δ · {place} "))
        .border_style(Style::new().fg(t.acc2))
        .style(Style::new().bg(t.panel));
    let inner = block.inner(r);
    f.render_widget(block, r);
    let field = Rect { height: 1, ..inner };
    let text = super::field::spans(
        w.field(),
        Style::new().fg(t.fg),
        Style::new().fg(t.fg).bg(t.sel),
    );
    let line = Line::from(
        [Span::styled("> ", Style::new().fg(t.acc))]
            .into_iter()
            .chain(text)
            .collect::<Vec<_>>(),
    );
    f.render_widget(Paragraph::new(line), field);
    if w.stage() == &Stage::Pick {
        f.set_cursor_position((field.x + 2 + w.field().cursor_width() as u16, field.y));
    }
    f.render_widget(
        Paragraph::new(Line::styled(
            "─".repeat(inner.width as usize),
            Style::new().fg(t.dim),
        )),
        Rect {
            y: inner.y + 1,
            height: 1,
            ..inner
        },
    );
    for (n, (text, row)) in body(w).into_iter().enumerate() {
        let at = Rect {
            y: inner.y + 2 + n as u16,
            height: 1,
            ..inner
        }
        .intersection(inner);
        let style = if row == Some(w.selected()) {
            Style::new().fg(t.bg).bg(t.acc)
        } else {
            Style::new().fg(t.fg)
        };
        f.render_widget(Paragraph::new(Line::styled(text, style)), at);
        fr.base_rows.extend(row.map(|i| (at, i)));
    }
}

#[cfg(test)]
#[path = "base_pick_tests.rs"]
mod tests;
