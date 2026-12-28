//! The reads of the rows, of their marks and of the rows of the source lines that a map between
//! shown rows and source lines does, from a list or from a store of the caller (DOC-2, BUDGET-1).
use crate::text::rejoin::Cont;
use std::borrow::Cow;
use std::ops::Range;

/// The rows of a read view as text, in a list or in a column.
pub trait Texts {
    fn count(&self) -> usize;
    fn text(&self, i: usize) -> Option<&String>;
    /// The rows `range`: a copy only when they are in more than one chunk.
    fn texts(&self, range: Range<usize>) -> Cow<'_, [String]>;
}

impl Texts for [String] {
    fn count(&self) -> usize {
        self.len()
    }

    fn text(&self, i: usize) -> Option<&String> {
        self.get(i)
    }

    fn texts(&self, range: Range<usize>) -> Cow<'_, [String]> {
        let end = range.end.min(self.len());
        Cow::Borrowed(&self[range.start.min(end)..end])
    }
}

impl Texts for Vec<String> {
    fn count(&self) -> usize {
        self.len()
    }

    fn text(&self, i: usize) -> Option<&String> {
        self.get(i)
    }

    fn texts(&self, range: Range<usize>) -> Cow<'_, [String]> {
        self.as_slice().texts(range)
    }
}

impl<const N: usize> Texts for [String; N] {
    fn count(&self) -> usize {
        N
    }

    fn text(&self, i: usize) -> Option<&String> {
        self.get(i)
    }

    fn texts(&self, range: Range<usize>) -> Cow<'_, [String]> {
        self.as_slice().texts(range)
    }
}

/// A mark of each row of a read view: code, or a row of an annotation.
pub trait Flags {
    fn flag(&self, i: usize) -> Option<bool>;
}

impl Flags for [bool] {
    fn flag(&self, i: usize) -> Option<bool> {
        self.get(i).copied()
    }
}

impl Flags for Vec<bool> {
    fn flag(&self, i: usize) -> Option<bool> {
        self.get(i).copied()
    }
}

impl<const N: usize> Flags for [bool; N] {
    fn flag(&self, i: usize) -> Option<bool> {
        self.get(i).copied()
    }
}

/// The row of each source line of a read view.
pub trait LineRows {
    fn count(&self) -> usize;
    fn row(&self, i: usize) -> Option<usize>;
    /// The count of the first of the first `n` lines whose rows `pred` holds for, which go up: a
    /// binary search.
    fn search(&self, n: usize, pred: impl Fn(usize) -> bool) -> usize {
        let (mut lo, mut hi) = (0, n.min(self.count()));
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if self.row(mid).is_some_and(&pred) {
                lo = mid + 1
            } else {
                hi = mid
            }
        }
        lo
    }
}

impl LineRows for [usize] {
    fn count(&self) -> usize {
        self.len()
    }

    fn row(&self, i: usize) -> Option<usize> {
        self.get(i).copied()
    }
}

impl LineRows for Vec<usize> {
    fn count(&self) -> usize {
        self.len()
    }

    fn row(&self, i: usize) -> Option<usize> {
        self.get(i).copied()
    }
}

impl<const N: usize> LineRows for [usize; N] {
    fn count(&self) -> usize {
        N
    }

    fn row(&self, i: usize) -> Option<usize> {
        self.get(i).copied()
    }
}

/// How each row of a read view continues the row above it where the wrap broke a line of the text
/// (PANES-70).
pub trait Conts {
    fn cont(&self, i: usize) -> Option<Cont>;
}

impl Conts for [Option<Cont>] {
    fn cont(&self, i: usize) -> Option<Cont> {
        self.get(i).copied().flatten()
    }
}

impl Conts for Vec<Option<Cont>> {
    fn cont(&self, i: usize) -> Option<Cont> {
        self.as_slice().cont(i)
    }
}

impl<const N: usize> Conts for [Option<Cont>; N] {
    fn cont(&self, i: usize) -> Option<Cont> {
        self.as_slice().cont(i)
    }
}
