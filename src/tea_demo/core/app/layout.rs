//! The geometry of the screen without a draw (chapter 6 of the zendo book). `update` and each
//! view take every area from here (LAYOUT-1, LAYOUT-2). The root only divides the screen: each
//! component says how it uses the area that it gets.

use ratatui::layout::{Constraint, Flex, Layout as Split, Position, Rect, Size};

use super::{Model, Overlay};
use crate::tea_demo::core::sizes::{MIN_FIELD, sides};
use crate::tea_demo::core::{board, conflict_dialog};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Layout {
    /// `needed` is the smallest screen with room for the rectangles and the status row. The
    /// field is still given: the board keeps its tiles for it (TEA-6).
    TooSmall {
        needed: Size,
        notice: Rect,
        field: Rect,
    },
    /// The panels, then one layer for each overlay, in the order of the stack (LAYOUT-5).
    Fits {
        board: board::Areas,
        status: Rect,
        overlays: Vec<Layer>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Layer {
    Conflict(conflict_dialog::Areas),
}

impl Layout {
    pub(super) fn field(&self) -> Rect {
        match self {
            Layout::TooSmall { field, .. } => *field,
            Layout::Fits { board, .. } => board.field,
        }
    }
}

pub(super) fn layout(model: &Model) -> Layout {
    let size = model.size;
    let screen = Rect::from((Position::ORIGIN, size));
    let field = Rect::new(0, 0, size.width, size.height.saturating_sub(1));
    if sides(field).is_none() {
        let [notice] = Split::vertical([Constraint::Length(2)])
            .flex(Flex::Center)
            .areas(screen);
        return Layout::TooSmall {
            needed: Size::new(MIN_FIELD.0, MIN_FIELD.1 + 1),
            notice,
            field,
        };
    }
    // An overlay does not move the panels under it (LAYOUT-6).
    let overlays = model.overlays.iter().map(|overlay| match overlay {
        Overlay::Conflict(_) => Layer::Conflict(conflict_dialog::areas(screen)),
    });
    Layout::Fits {
        board: board::areas(field),
        status: Rect::new(0, field.height, size.width, 1),
        overlays: overlays.collect(),
    }
}

#[cfg(test)]
#[path = "layout_tests.rs"]
mod tests;
