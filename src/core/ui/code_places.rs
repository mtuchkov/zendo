//! The list of the places of a name over the note pane (NAV-6): the file, the line and the text of
//! each place, the selected one in the colors of a selection; a row takes a click.
use super::*;
use crate::lsp::client::Kind;

/// The area of the list in the note pane `pane`: as high as its places and its border, at most
/// the pane, one column in from each side.
pub(super) fn places_rect(app: &App, pane: Rect) -> Rect {
    let n = crate::core::app::code_nav::list(app).map_or(0, |l| l.places.len());
    let height = (n.min(usize::from(u16::MAX)) as u16).saturating_add(2).min(pane.height);
    Rect { x: pane.x + 1, y: pane.y, width: pane.width.saturating_sub(2), height }
}

/// The title of the list of a request of `kind` with `n` places.
fn title(kind: Kind, n: usize) -> String {
    let what = match kind {
        Kind::Definition => "definitions",
        Kind::TypeDefinition => "type definitions",
        Kind::Implementation => "implementations",
        Kind::References => "uses",
        Kind::Hover => "places",
    };
    format!(" {n} {what} · enter opens · esc closes ")
}

/// The row of a place: the file, the line from 1, and the text of the line.
fn row_text(app: &App, place: &crate::lsp::client::Place) -> String {
    format!("{}:{}  {}", crate::core::app::info::rel(app, &place.path), place.line + 1, place.text.trim())
}

/// The list in its area `r`: the rows around the selection, so that it shows.
pub(super) fn draw_places(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, r: Rect) {
    let Some(list) = crate::core::app::code_nav::list(app) else { return };
    f.render_widget(Clear, r);
    let block = Block::bordered().title(title(list.kind, list.places.len())).border_style(Style::new().fg(t.acc2)).style(Style::new().bg(t.panel));
    let inner = block.inner(r);
    f.render_widget(block, r);
    let rows = usize::from(inner.height).max(1);
    let top = list.selected.saturating_sub(rows - 1);
    for (n, (i, place)) in list.places.iter().enumerate().skip(top).take(rows).enumerate() {
        let at = Rect { y: inner.y + n as u16, height: 1, ..inner };
        let style = if i == list.selected { Style::new().fg(t.bg).bg(t.acc) } else { Style::new().fg(t.fg) };
        f.render_widget(Paragraph::new(Line::styled(row_text(app, place), style)), at);
        fr.place_rows.push((at, i));
    }
}
