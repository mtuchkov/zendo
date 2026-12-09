//! The reads that fill the windows: the head and the tail at the open, and the place round the
//! view. Each read is in whole blocks of the index and fits its window: it starts at a block start,
//! and ends at a block end or at the end of the document, unless one block alone is longer than
//! the window, which then holds the start of that block; a tail is then not read.
use std::ops::Range;

use super::{Kind, Read, Windows};

impl Windows {
    /// The reads of the head and of the tail that the windows do not hold yet; none for an empty
    /// document, and no tail when the head reaches the end.
    pub fn first_reads(&self) -> Vec<Read> {
        let lines = self.index.lines();
        let Some(head) = self.index.reach(0..lines.min(2 * self.shape.margin).max(1)) else { return Vec::new() };
        let head = Read { kind: Kind::Head, bytes: self.forward(0, head.end, self.pinned_cap()) };
        let tail = self.index.reach(lines.saturating_sub(2 * self.shape.margin)..lines).and_then(|tail| self.back(tail.start, self.pinned_cap())).map(|bytes| Read { kind: Kind::Tail, bytes });
        let tail = tail.filter(|tail| tail.bytes.end > head.bytes.end && self.tail.is_none());
        Some(head).filter(|_| self.head.is_none()).into_iter().chain(tail).collect()
    }

    /// The read of the place for `view`, a span of lines, when the windows do not hold all its
    /// lines and no window holds the read already: the blocks of the view with the margin on each side,
    /// without the lines at its ends that the head or the tail hold. The read leaves out no line
    /// that a place window holds: the read may push that window out of the ring. When the read is
    /// longer than the ring, it starts at the first line of the view that the head does not hold,
    /// and goes as far as the ring holds; the lines of the view past that reach stay not held, and
    /// `want` gives `None` for them: the ring cannot hold the view. The read does not depend on the
    /// place windows, so that after it is taken, `want` gives `None` for the same view.
    pub fn want(&self, view: Range<usize>) -> Option<Read> {
        let lines = self.index.lines();
        let view = view.start.min(lines)..view.end.min(lines);
        let around = view.start.saturating_sub(self.shape.margin)..view.end.saturating_add(self.shape.margin).min(lines);
        let pinned = self.pinned_lines();
        let (unpinned, seen) = (around.start.max(pinned.start)..around.end.min(pinned.end), view.start.max(pinned.start)..view.end.min(pinned.end));
        let reach = self.index.reach(unpinned)?;
        let cap = self.cap(Kind::Place);
        let start = if reach.end - reach.start <= cap { reach.start } else { self.index.reach(seen)?.start };
        let read = Read { kind: Kind::Place, bytes: self.forward(start, reach.end, cap) };
        let missed = self.had(view).any(|had| had.is_none());
        let held = self.ranges().any(|(_, bytes)| bytes.start <= read.bytes.start && read.bytes.end <= bytes.end);
        (missed && !held).then_some(read)
    }

    /// The lines that neither the head nor the tail holds whole: the lines after the whole lines
    /// of the head, a window from the start of the document, and before the lines that start in the
    /// tail, a window to its end. It does not depend on the place windows.
    fn pinned_lines(&self) -> Range<usize> {
        let (lines, len, block) = (self.index.lines(), self.index.bytes(), self.index.block());
        let head = self.head.as_ref().filter(|head| head.start == 0).map_or(0, |head| match head.bytes().end {
            end if end == len => lines,
            end if end.is_multiple_of(block) => self.index.line_at_block(end / block).unwrap_or(0),
            _ => head.text.iter().filter(|byte| **byte == b'\n').count(),
        });
        // The line that holds the first byte of the tail may start before it: it is not pinned.
        let tail = self.tail.as_ref().filter(|tail| tail.bytes().end == len).map_or(lines, |tail| match tail.start {
            0 => 0,
            start => self.index.line_at_block(start / block).map_or(lines, |line| line + 1),
        });
        head..tail.max(head)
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
    /// start that `cap` reaches back; none when the last block alone is longer than `cap`: a tail
    /// that does not hold the end of the document is no tail.
    fn back(&self, start: u64, cap: u64) -> Option<Range<u64>> {
        let (end, block) = (self.index.bytes(), self.index.block());
        if end - start <= cap {
            return Some(start..end);
        }
        let first = (end - cap).div_ceil(block) * block;
        (first < end).then_some(first..end)
    }
}
