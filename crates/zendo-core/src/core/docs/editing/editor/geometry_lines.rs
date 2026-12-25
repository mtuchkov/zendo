//! The reads of the rows and of their marks from a column of the read view (DOC-2, BUDGET-1), for
//! the map between the rows and the source lines (`core::shared::row_map`).
use super::Column;
use crate::core::shared::row_lines::{Flags, Texts};
use std::borrow::Cow;
use std::ops::Range;

impl Texts for Column<String> {
    fn count(&self) -> usize {
        self.len()
    }

    fn text(&self, i: usize) -> Option<&String> {
        self.get(i)
    }

    fn texts(&self, range: Range<usize>) -> Cow<'_, [String]> {
        self.slice(range)
    }
}

impl Flags for Column<bool> {
    fn flag(&self, i: usize) -> Option<bool> {
        self.get(i).copied()
    }
}
