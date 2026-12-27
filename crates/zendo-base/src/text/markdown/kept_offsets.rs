//! The sums before each block (D17-5, BUDGET-1), with a shift of the sums from a block on that
//! waits until a read: a render of a window moves the sums of the blocks after it with no write of
//! each of them, so that the work of a key follows the window, not the length of the document.
use super::sums::Sums;
use std::cell;
use std::ops::Range;

/// The sums before each block and after the last one.
#[derive(Clone, Debug)]
pub(super) struct Offsets {
    /// The sums as written: from the entry `from` on, `by` is still to add to each, with a wrap,
    /// so that a shift back is an add too.
    v: Vec<Sums>,
    from: usize,
    by: Sums,
}

fn add(a: Sums, b: Sums) -> Sums {
    (
        a.0.wrapping_add(b.0),
        a.1.wrapping_add(b.1),
        a.2.wrapping_add(b.2),
    )
}

fn sub(a: Sums, b: Sums) -> Sums {
    (
        a.0.wrapping_sub(b.0),
        a.1.wrapping_sub(b.1),
        a.2.wrapping_sub(b.2),
    )
}

const ZERO: Sums = (0, 0, 0);

thread_local! {
    /// The blocks and the sums that the updates and the renders of windows of this thread looked
    /// at: a test counts the work of a key (BUDGET-1).
    static WORK: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// `n` more blocks or sums looked at.
pub(super) fn work(n: usize) {
    WORK.set(WORK.get() + n);
}

/// The blocks and the sums that this thread looked at so far (BUDGET-1).
#[cfg(test)]
pub(super) fn worked() -> usize {
    WORK.get()
}

impl Offsets {
    /// The sums of a document with no block.
    pub(super) fn new() -> Self {
        Offsets {
            v: vec![ZERO],
            from: 1,
            by: ZERO,
        }
    }

    pub(super) fn len(&self) -> usize {
        self.v.len()
    }

    /// The sums before the block `i`, or after the last block.
    pub(super) fn get(&self, i: usize) -> Sums {
        if i >= self.from {
            add(self.v[i], self.by)
        } else {
            self.v[i]
        }
    }

    pub(super) fn last(&self) -> Option<Sums> {
        self.len().checked_sub(1).map(|i| self.get(i))
    }

    /// The sums of the entries `range`, in order.
    pub(super) fn range(
        &self,
        range: Range<usize>,
    ) -> impl DoubleEndedIterator<Item = Sums> + ExactSizeIterator + Clone + '_ {
        range.map(|i| self.get(i))
    }

    /// The count of the first entries of `range` for which `pred` holds, as `partition_point` of
    /// a slice of them: a binary search.
    pub(super) fn search(&self, range: Range<usize>, pred: impl Fn(&Sums) -> bool) -> usize {
        let (mut lo, mut hi) = (range.start, range.end);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if pred(&self.get(mid)) {
                lo = mid + 1
            } else {
                hi = mid
            }
        }
        lo - range.start
    }

    /// The entries `range` written again with the sums `made`.
    pub(super) fn splice(&mut self, range: Range<usize>, made: impl Iterator<Item = Sums>) {
        let (len, by) = (range.len(), self.by);
        let lazy = self.from < range.end;
        let made: Vec<Sums> = made.map(|s| if lazy { sub(s, by) } else { s }).collect();
        let now = made.len();
        self.v.splice(range.clone(), made);
        self.from = if lazy {
            self.from.min(range.start)
        } else {
            self.from + now - len
        };
    }

    /// The entries from `n` on go.
    pub(super) fn truncate(&mut self, n: usize) {
        self.v.truncate(n);
        self.from = self.from.min(n);
    }

    /// The sums `made` after the last entry.
    pub(super) fn extend(&mut self, made: impl Iterator<Item = Sums>) {
        let end = self.len();
        self.splice(end..end, made);
    }

    /// The sums from the entry `j` on move by `d`: the cheaper of the writes that keep one shift
    /// waiting (BUDGET-1).
    pub(super) fn shift_from(&mut self, j: usize, d: Sums) {
        let len = self.len();
        if j >= len || d == ZERO {
            return;
        }
        if self.by == ZERO {
            (self.from, self.by) = (j, d);
            return;
        }
        let (from, by) = (self.from, self.by);
        // The shift that waits is written for each entry from `from` on, and the new one waits.
        let all = len - from;
        let between = from.abs_diff(j);
        let after = if j >= from { len - j } else { usize::MAX };
        if after <= between.min(all) {
            self.settle(j..len, d);
        } else if between <= all {
            // The entries between keep their reads under the new place of the wait.
            if j >= from {
                self.settle(from..j, by)
            } else {
                self.settle(j..from, sub(ZERO, by))
            }
            (self.from, self.by) = (j, add(by, d));
        } else {
            self.settle(from..len, by);
            (self.from, self.by) = (j, d);
        }
    }

    /// The rows of the entries `range` move by `d`.
    pub(super) fn add_rows(&mut self, range: Range<usize>, d: isize) {
        work(range.len());
        self.v[range]
            .iter_mut()
            .for_each(|s| s.1 = s.1.wrapping_add_signed(d));
    }

    /// `d` added to each entry of `range`, as written.
    fn settle(&mut self, range: Range<usize>, d: Sums) {
        work(range.len());
        self.v[range].iter_mut().for_each(|s| *s = add(*s, d));
    }
}

#[cfg(test)]
#[path = "kept_offsets_tests.rs"]
mod tests;
