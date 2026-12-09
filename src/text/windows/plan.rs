//! The reads that fill the windows: the head and the tail at the open, and the place round the
//! view. Each read is in whole blocks of the index and fits its window: it starts at a block start,
//! and ends at a block end or at the end of the document, unless one block alone is longer than
//! the window, which then holds the start of that block.
use std::ops::Range;

use super::{Kind, Read, Windows};

impl Windows {
    /// The reads of the head and of the tail that the windows do not hold yet; none for an empty
    /// document, and no tail when the head reaches the end.
    pub fn first_reads(&self) -> Vec<Read> {
        let lines = self.index.lines();
        let Some(head) = self.index.reach(0..lines.min(2 * self.shape.margin).max(1)) else { return Vec::new() };
        let head = Read { kind: Kind::Head, bytes: self.forward(0, head.end, self.pinned_cap()) };
        let tail = self.index.reach(lines.saturating_sub(2 * self.shape.margin)..lines).map(|tail| Read { kind: Kind::Tail, bytes: self.back(tail.start, self.pinned_cap()) });
        let tail = tail.filter(|tail| tail.bytes.end > head.bytes.end && self.tail.is_none());
        Some(head).filter(|_| self.head.is_none()).into_iter().chain(tail).collect()
    }

    /// The read of the place for `view`, a span of lines, when the windows do not hold all its
    /// lines: the blocks of the view with the margin on each side, without the lines at its ends
    /// that the head or the tail hold. The read leaves out no line that a place window holds: the
    /// read may push that window out of the ring. When the read is longer than the ring, it starts
    /// at the first line of the view that the head does not hold, and goes as far as the ring
    /// holds.
    pub fn want(&self, view: Range<usize>) -> Option<Read> {
        let lines = self.index.lines();
        let view = view.start.min(lines)..view.end.min(lines);
        let around = view.start.saturating_sub(self.shape.margin)..view.end.saturating_add(self.shape.margin).min(lines);
        let had: Vec<Option<Kind>> = self.had(around.clone()).collect();
        let at = |line: usize| had[line - around.start];
        view.clone().find(|&line| at(line).is_none())?;
        let unpinned = |line: &usize| !matches!(at(*line), Some(Kind::Head | Kind::Tail));
        let (first, last) = (around.clone().find(unpinned)?, around.clone().rev().find(unpinned)?);
        let reach = self.index.reach(first..last + 1)?;
        let cap = self.cap(Kind::Place);
        let start = if reach.end - reach.start <= cap { reach.start } else { self.index.reach(view.clone().find(unpinned)?..last + 1)?.start };
        Some(Read { kind: Kind::Place, bytes: self.forward(start, reach.end, cap) })
    }

    /// The bytes from `start`, a block start, to `end`, cut at the last block end that `cap`
    /// reaches; within the first block when that block alone is longer than `cap`.
    pub(super) fn forward(&self, start: u64, end: u64, cap: u64) -> Range<u64> {
        if end - start <= cap {
            return start..end;
        }
        let blocks = cap / self.index.block() * self.index.block();
        start..start + if blocks > 0 { blocks } else { cap }
    }

    /// The bytes from `start`, a block start, to the end of the document, from the first block
    /// start that `cap` reaches back; the start of the last block when that block alone is longer.
    fn back(&self, start: u64, cap: u64) -> Range<u64> {
        let (end, block) = (self.index.bytes(), self.index.block());
        if end - start <= cap {
            return start..end;
        }
        let first = (end - cap).div_ceil(block) * block;
        let last = (end - 1) / block * block;
        if first < end { first..end } else { last..last + cap }
    }
}
