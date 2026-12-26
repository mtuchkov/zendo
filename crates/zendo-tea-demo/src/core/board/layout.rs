//! The geometry of the board without a draw (LAYOUT-1): `update` and `view` of the board get
//! their areas from here, through the layout of the parent (LAYOUT-2).

use ratatui::layout::Rect;

/// The label of the button.
pub(super) const BUTTON: &str = "[ new seed ]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Areas {
    /// Where the tiles live.
    pub field: Rect,
    pub button: Rect,
}

pub fn areas(field: Rect) -> Areas {
    let width = u16::try_from(BUTTON.len()).expect("a short label");
    Areas {
        field,
        button: Rect::new(field.x + 1, field.y + 1, width, 1).intersection(field),
    }
}
