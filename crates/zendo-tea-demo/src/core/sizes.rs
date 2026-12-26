//! The sizes of a rectangle (TEA-5), and the smallest field that has room for one (TEA-6). The
//! board and the layout share this rule, so it belongs to neither.

use std::ops::RangeInclusive;

use ratatui::layout::Rect;

/// The shortest side, in columns.
const MIN_SIDE: u16 = 10;
/// A cell is about twice as high as it is wide, so a row counts as two columns: a rectangle with
/// equal sides looks square.
const ROW: u16 = 2;

/// The allowed widths in columns and heights in rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sides {
    pub width: RangeInclusive<u16>,
    pub height: RangeInclusive<u16>,
}

/// The smallest field that has room for a rectangle.
pub const MIN_FIELD: (u16, u16) = (MIN_SIDE * 8, MIN_SIDE * 8 / ROW);

/// The allowed sides, or `None` when the field is too small for any rectangle.
pub fn sides(field: Rect) -> Option<Sides> {
    let max = field.width.min(field.height.saturating_mul(ROW)) / 8;
    (max >= MIN_SIDE).then_some(Sides {
        width: MIN_SIDE..=max,
        height: MIN_SIDE / ROW..=max / ROW,
    })
}

#[cfg(test)]
#[path = "sizes_tests.rs"]
mod tests;
