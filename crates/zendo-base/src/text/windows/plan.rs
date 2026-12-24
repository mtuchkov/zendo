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
        let Some(head) = self.index.reach(0..lines.min(2 * self.shape.margin).max(1)) else {
            return Vec::new();
        };
        let head = Read {
            kind: Kind::Head,
            bytes: self.forward(0, head.end, self.pinned_cap()),
        };
        let tail = self
            .index
            .reach(lines.saturating_sub(2 * self.shape.margin)..lines)
            .and_then(|tail| self.back(tail.start, self.pinned_cap()))
            .map(|bytes| Read {
                kind: Kind::Tail,
                bytes,
            });
        let tail = tail.filter(|tail| tail.bytes.end > head.bytes.end && self.tail.is_none());
        self.head
            .is_none()
            .then_some(head)
            .into_iter()
            .chain(tail)
            .collect()
    }

    /// The read of the place for `view`, a span of lines, when the windows do not hold all its
    /// lines and no window holds the read already: the blocks of the view with the margin on each side,
    /// without the lines at its ends that the head or the tail hold. The read leaves out no line
    /// that a place window holds: the read may push that window out of the ring. When the read is
    /// longer than the ring, it starts at the first line of the view that the head does not hold,
    /// and goes as far as the ring holds. When the lines of the view alone are longer than the
    /// ring, each line gets a share of the ring instead (`shares`, A6W-90), one read at a time. The
    /// reads do not depend on the place windows, so that once they are taken, `want` gives `None`
    /// for the same view.
    pub fn want(&self, view: Range<usize>) -> Option<Read> {
        let lines = self.index.lines();
        let view = view.start.min(lines)..view.end.min(lines);
        let around = view.start.saturating_sub(self.shape.margin)
            ..view.end.saturating_add(self.shape.margin).min(lines);
        let pinned = self.pinned_lines();
        let (unpinned, seen) = (
            around.start.max(pinned.start)..around.end.min(pinned.end),
            view.start.max(pinned.start)..view.end.min(pinned.end),
        );
        let reach = self.index.reach(unpinned)?;
        let cap = self.cap(Kind::Place);
        let shares = if reach.end - reach.start > cap {
            self.shares(seen.clone())
        } else {
            Vec::new()
        };
        if shares.len() > self.whole(&seen) {
            let mut shares = shares.into_iter();
            return shares
                .find(|(line, bytes)| !self.got(*line, bytes.end) && !self.covered(bytes))
                .map(|(_, bytes)| Read {
                    kind: Kind::Place,
                    bytes,
                });
        }
        let start = if reach.end - reach.start <= cap {
            reach.start
        } else {
            self.index.reach(seen)?.start
        };
        let read = Read {
            kind: Kind::Place,
            bytes: self.forward(start, reach.end, cap),
        };
        let missed = self.had(view).any(|had| had.is_none());
        (missed && !self.covered(&read.bytes)).then_some(read)
    }

    /// The reads of the lines of `seen` when one read of the ring holds fewer of them than shares
    /// do (A6W-90): each line gets a share of the ring from the block of the newline before it, at
    /// least two blocks, so that the share holds the start of the line and a block after it; a line
    /// that the read of the line before holds whole, or with a block after its start, takes that
    /// read. Only the reads that the ring holds together are given: the lines past them stay not
    /// read, so that the reads of one view never push out each other and the view settles.
    fn shares(&self, seen: Range<usize>) -> Vec<(usize, Range<u64>)> {
        let (block, cap) = (self.index.block(), self.cap(Kind::Place));
        let Some(end) = self.index.reach(seen.clone()).map(|reach| reach.end) else {
            return Vec::new();
        };
        let share = (cap / seen.len().max(1) as u64 / block * block)
            .max(2 * block)
            .min(cap);
        let (mut used, mut last) = (0, None::<Range<u64>>);
        seen.map_while(|line| {
            let start = self.index.newline_block(line).map_or(0, |at| at * block);
            let bytes = match last.clone() {
                Some(last) if self.inside(line, start, &last) => last,
                _ => {
                    let bytes = self.forward(start, end, share);
                    used += bytes.end - bytes.start;
                    bytes
                }
            };
            last = Some(bytes.clone());
            (used <= cap).then_some((line, bytes))
        })
        .collect()
    }

    /// Whether the read `last` holds `line`, whose newline before is in the block at `start`: its
    /// start and a block after it, or its start and its end.
    fn inside(&self, line: usize, start: u64, last: &Range<u64>) -> bool {
        let block = self.index.block();
        let ends = self
            .index
            .newline_block(line + 1)
            .map_or(last.end == self.index.bytes(), |at| {
                (at + 1) * block <= last.end
            });
        start + block < last.end && (start + 2 * block <= last.end || ends)
    }

    /// The lines of `seen` that one read of the ring from its first line holds whole.
    fn whole(&self, seen: &Range<usize>) -> usize {
        let Some(reach) = self.index.reach(seen.clone()) else {
            return 0;
        };
        let end = self
            .forward(reach.start, reach.end, self.cap(Kind::Place))
            .end;
        let ended = if end == self.index.bytes() {
            self.index.lines()
        } else {
            self.index
                .line_at_block(end / self.index.block())
                .unwrap_or(0)
        };
        ended.saturating_sub(seen.start).min(seen.len())
    }

    /// Whether a window holds all of `bytes`.
    fn covered(&self, bytes: &Range<u64>) -> bool {
        self.ranges()
            .any(|(_, held)| held.start <= bytes.start && bytes.end <= held.end)
    }

    /// The lines that neither the head nor the tail holds whole: the lines after the whole lines
    /// of the head, a window from the start of the document, and before the lines that start in the
    /// tail, a window to its end. It does not depend on the place windows.
    fn pinned_lines(&self) -> Range<usize> {
        let (lines, len, block) = (self.index.lines(), self.index.bytes(), self.index.block());
        let head = self
            .head
            .as_ref()
            .filter(|head| head.start == 0)
            .map_or(0, |head| match head.bytes().end {
                end if end == len => lines,
                end if end.is_multiple_of(block) => {
                    self.index.line_at_block(end / block).unwrap_or(0)
                }
                _ => head.text.iter().filter(|byte| **byte == b'\n').count(),
            });
        // The line that holds the first byte of the tail may start before it: it is not pinned.
        let tail = self
            .tail
            .as_ref()
            .filter(|tail| tail.bytes().end == len)
            .map_or(lines, |tail| match tail.start {
                0 => 0,
                start => self
                    .index
                    .line_at_block(start / block)
                    .map_or(lines, |line| line + 1),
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
