//! The note pane for a code file: the column of the code, and the line numbers on its left
//! (`core::shared::gutter`).
use super::{Rect, column};
use crate::text::code::gutter;

/// The line numbers and the text column, `width` chars wide, of a code file of `n` lines.
pub(in crate::core) fn code_column(area: Rect, width: u16, n: usize) -> (Rect, Rect) {
    let all = column(area, width + gutter(n));
    let g = gutter(n).min(all.width / 4);
    (
        Rect { width: g, ..all },
        Rect {
            x: all.x + g,
            width: all.width - g,
            ..all
        },
    )
}

#[cfg(test)]
#[path = "code_pane_tests.rs"]
mod tests;
