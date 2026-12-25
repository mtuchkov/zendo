//! The reads of the rows of a column of the editor, for the map between shown rows and source
//! lines (`shared::row_map`, DOC-2, BUDGET-1).
use super::Column;
pub use crate::core::shared::row_texts::{Flags, LineRows, Texts};
use std::borrow::Cow;
use std::ops::Range;

impl Texts for Column<String> {
    fn count(&self) -> usize {
        self.len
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
