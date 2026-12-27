//! The hover in code over the note pane (docs/zendo/panes/code-hover.md): under its name, or over
//! it where the room below is too small; at most as wide as the text column and half as high as the
//! note pane; its rows, which the model lays with no theme, in the colors of the theme (NAV-11,
//! NAV-13, NAV-17). Its text is a region of the mouse: a drag selects in it.
use super::{App, Block, Cache, Clear, Focus, Frame, Paragraph, Rect, Region, Style, Theme};
use crate::core::app::code_nav::hover;
use crate::core::app::query;
use crate::core::shared::ink;
use ratatui::widgets::Padding;

/// The cells of the border and of the padding of the hover, on each axis.
const FRAME: (usize, usize) = (4, 2);

/// The cells of the text of a hover of `width` by `height` cells: inside its border and padding.
pub(in crate::core) fn text_size(width: u16, height: u16) -> (usize, usize) {
    (
        usize::from(width).saturating_sub(FRAME.0),
        usize::from(height).saturating_sub(FRAME.1),
    )
}

/// The area of a hover of `size` cells for the name at the cell `at` of the screen, in the text
/// column `col` of the note pane `pane`: under the name, or over it when the room below is too
/// small and the room over it is larger; at most as wide as the column and half as high as the pane
/// (NAV-11, NAV-13). None when it has no room.
pub(super) fn place(col: Rect, pane: Rect, at: (u16, u16), size: (usize, usize)) -> Option<Rect> {
    let width = size.0.min(usize::from(col.width)) as u16;
    let height = size.1.min(usize::from(pane.height / 2)) as u16;
    let (below, above) = (
        col.bottom().saturating_sub(at.1 + 1),
        at.1.saturating_sub(col.y),
    );
    let (y, height) = if height <= below || below >= above {
        (at.1 + 1, height.min(below))
    } else {
        (at.1 - height.min(above), height.min(above))
    };
    let x = at.0.min(col.right().saturating_sub(width)).max(col.x);
    (height > 2 && width > 4).then_some(Rect {
        x,
        y,
        width,
        height,
    })
}

/// The hover that shows, over the text column `col` of the note pane `pane`: its area.
fn area(app: &App, col: Rect, pane: Rect) -> Option<Rect> {
    let h = hover::shown(app)?;
    let y = h
        .row
        .checked_sub(query::docs(app).read_scroll())
        .filter(|y| *y < usize::from(col.height))?;
    place(
        col,
        pane,
        (col.x + h.x, col.y + y as u16),
        (h.width + FRAME.0, h.rows.len() + FRAME.1),
    )
}

/// The hover over the note pane, after the panes and under the overlays: its rows from the first
/// row of its scroll (NAV-13).
pub(super) fn draw_hover(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme) {
    let col = fr
        .regions
        .iter()
        .find(|(r, _)| *r == Region::Note)
        .map(|(_, a)| *a);
    let pane = fr
        .pane_rects
        .iter()
        .find(|(p, _)| *p == Focus::Note)
        .map(|(_, a)| *a);
    let (Some(area), Some(h)) = (
        col.zip(pane).and_then(|(col, pane)| area(app, col, pane)),
        hover::shown(app),
    ) else {
        return;
    };
    let block = Block::bordered()
        .border_style(Style::new().fg(t.acc2))
        .style(Style::new().bg(t.panel).fg(t.fg))
        .padding(Padding::horizontal(1));
    let inner = block.inner(area);
    let scroll = h
        .scroll
        .min(h.rows.len().saturating_sub(usize::from(inner.height)));
    let end = (scroll + usize::from(inner.height)).min(h.rows.len());
    f.render_widget(Clear, area);
    f.render_widget(
        Paragraph::new(ink::lines(&h.rows[scroll..end], t)).block(block),
        area,
    );
    fr.regions.push((Region::Hover, inner));
    fr.hover = Some(area);
}

#[cfg(test)]
#[path = "code_hover_tests.rs"]
mod tests;
