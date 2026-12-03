//! The blocks of a window of rows made current before a view draws them or a move counts them
//! (DOC-25): the blocks of another width wrap again from the state at their start, and the walk
//! goes on from the first block whose state is not current.
use super::*;
use std::ops::Range;

impl Kept {
    /// The first row that the last update or render of a window changed: the rows before it are
    /// the same (DOC-25).
    pub fn changed(&self) -> usize {
        self.offsets[self.changed.min(self.blocks.len())].1
    }

    /// Whether each block whose rows meet the rows `rows` is current (DOC-25).
    pub fn current_in(&self, rows: Range<usize>) -> bool {
        self.blocks_in(rows).all(|i| self.view(i).is_some_and(|v| v.state == BlockState::Current))
    }

    /// The same text, with the blocks of the rows `rows` current: a block of another width wraps
    /// again from the state at its start, and the walk goes on from the first block whose state is
    /// not current up to the end of the rows; the blocks between are rendered too, since the state
    /// at the start of the rows comes from them (DOC-25).
    pub fn extend(&mut self, rows: Range<usize>) {
        // The blocks of no rows just before the rows, as the title, wrap too.
        let mut first = self.blocks_in(rows.clone()).start;
        while first > 0 && self.offsets[first - 1].1 == self.offsets[first].1 {
            first -= 1;
        }
        let src = std::mem::take(&mut self.src);
        let mut out = std::mem::take(&mut self.blocks);
        self.begin(out.len(), false);
        self.changed = usize::MAX;
        // The walk keeps the blocks whose state is the same, also of another width: they wrap
        // again after it.
        while self.rewrap(&mut out, first, rows.end) < rows.end && self.stale.is_some_and(|s| s < out.len()) {
            self.render_stale(&src, &mut out, Some(rows.end));
        }
        self.finish(&src, out);
        self.src = src;
    }

    /// The blocks of another width from the block `first`, before the first block whose state is
    /// not current, wrapped again up to the row `end`; the row where the blocks wrapped end.
    pub(super) fn rewrap(&mut self, out: &mut [Block], first: usize, end: usize) -> usize {
        let chain = self.stale.unwrap_or(out.len()).min(out.len());
        let mut row = self.prefix(out, first.min(chain)).1;
        for (i, slot) in out.iter_mut().enumerate().take(chain).skip(first) {
            if row >= end {
                break;
            }
            if slot.width != self.width {
                self.changed = self.changed.min(i);
                self.touch(i);
            }
            let same = slot.width == self.width || self.wrap(slot);
            row += slot.text.len();
            if !same {
                self.stale = Some(i + 1);
                break;
            }
        }
        row
    }

    /// The block `slot` wrapped again at the width of the document, from the state at its start:
    /// false when its state at its end is not the one of before, which a width does not change.
    fn wrap(&mut self, slot: &mut Block) -> bool {
        let mut block = self.block(&slot.src, slot.at.clone());
        (block.fenced, block.fenced_end) = (slot.fenced, slot.fenced_end);
        let old = std::mem::replace(slot, block);
        let same = old.end == slot.end;
        self.put_spare(old);
        same
    }

    /// A block whose state is not current above the limit renders, with the blocks after it.
    pub(super) fn render_stale(&mut self, src: &[(String, Mark)], out: &mut Vec<Block>, limit: Option<usize>) {
        while let Some(s) = self.stale.filter(|&s| limit.is_none_or(|l| self.prefix(out, s).1 < l)) {
            self.stale = self.resume(src, &Change::none(), out, s, limit);
        }
    }
}
