//! The blocks of a window of rows made current before a view draws them or a move counts them
//! (DOC-25): the blocks of another width wrap again from the state at their start, and the walk
//! goes on from the first block whose state is not current.
use super::{Block, BlockState, Change, Kept, Mark};
use std::mem;
use std::ops::Range;

impl Kept {
    /// The first row that the last update or render of a window changed: the rows before it are
    /// the same (DOC-25).
    pub fn changed(&self) -> usize {
        self.offsets.get(self.changed.min(self.blocks.len())).1
    }

    /// Whether each block whose rows meet the rows `rows` is current (DOC-25).
    pub fn current_in(&self, rows: Range<usize>) -> bool {
        self.blocks_in(rows)
            .all(|i| self.view(i).is_some_and(|v| v.state == BlockState::Current))
    }

    /// The same text, with the blocks of the rows `rows` current: a block of another width wraps
    /// again from the state at its start. Rows after the first block that is not current render
    /// from the states at the start of their blocks that the count of the words found, with no
    /// walk over the blocks above them (D16-8, BUDGET-1); else the walk goes on from the first
    /// block whose state is not current up to the end of the rows, and skims the blocks above the
    /// rows (DOC-25). The rows are the ones before the call:
    /// the skim of the blocks above them takes rows away, and the blocks that were at the rows
    /// are current after it, at their new rows; the caller finds them by their place in the
    /// text, and asks again for the rows that it shows then (D22-4).
    pub fn extend(&mut self, rows: Range<usize>) {
        self.window(rows, true);
    }

    /// The rows `rows` current, as `extend`; with `lit`, rows after the first block that is not
    /// current render from the states that the count of the words found (D16-8).
    pub(super) fn window(&mut self, rows: Range<usize>, lit: bool) {
        self.window_at(rows, lit, self.width);
    }

    /// The text of before at `width` up to `limit`, as `update` with the same lines: a new head or
    /// width of the text, which compares and copies no line (BUDGET-1).
    pub fn rekey(&mut self, width: usize, limit: Option<usize>) {
        let n = self.src.len();
        self.apply(Change::known(n, n, n, 0), Vec::new(), width, limit);
    }

    /// An update of the same text under a new key: the head or the width changed, no line. The
    /// rows `top..limit`, from the row that `skim_above` named, are made current as a window makes
    /// them, at `width`: the blocks above them keep their states, with no walk over them (DOC-25,
    /// BUDGET-1). False when the text changed or no window is named: the update walks.
    pub(super) fn rekeyed(&mut self, change: &Change, width: usize, limit: Option<usize>) -> bool {
        let n = self.src.len();
        let same =
            (change.same(), change.old_end, change.new_end) == (n, n, n) && !self.blocks.is_empty();
        let Some((top, end)) = limit
            .filter(|_| same)
            .and_then(|end| Some((self.skim_row.take()?, end)))
        else {
            return false;
        };
        self.window_at(top..end, true, width);
        true
    }

    /// The rows `rows` current at `width`, as `window`: a new width keeps the rows of the old width
    /// of the blocks out of the rows, not current (DOC-17).
    fn window_at(&mut self, rows: Range<usize>, lit: bool, width: usize) {
        // Rows up to the end take the blocks of no rows at the end too (DOC-25).
        let rows = if rows.end >= self.totals().0 {
            rows.start..usize::MAX
        } else {
            rows
        };
        // The blocks of no rows just before the rows, as a line of only tags, wrap too.
        let mut first = self.blocks_in(rows.clone()).start;
        while first > 0 && self.offsets.get(first - 1).1 == self.offsets.get(first).1 {
            first -= 1;
        }
        let src = mem::take(&mut self.src);
        let mut out = mem::take(&mut self.blocks);
        self.begin(out.len(), width != self.width);
        (self.width, self.changed) = (width, usize::MAX);
        // Rows after the first block that is not current render from the states that the count
        // of the words found, with no walk over the blocks above them (D16-8, BUDGET-1); else the
        // blocks that are not current above the rows are skimmed.
        if !(lit && self.render_lit(&src, &mut out, first, rows.end)) {
            self.skim_to(first);
            // The walk keeps the blocks whose state is the same, also of another width: they wrap
            // again after it.
            let mut end = rows.end;
            while self.rewrap(&src, &mut out, first, end) < end
                && self.stale.is_some_and(|s| s < out.len())
            {
                self.render_stale(&src, &mut out, Some(rows.end));
                (first, end) = (
                    self.pass.window.unwrap_or(first),
                    self.limit_now(Some(rows.end)).unwrap_or(end),
                );
            }
        }
        self.finish(&src, out);
        self.src = src;
    }

    /// The blocks from the block `first` up to the row `end`, all after the first block that is
    /// not current: each one whose rows are not of the state at its start that the count of the
    /// words found renders in place from that state (D16-8, BUDGET-1). False when the first block
    /// that would render has no such state, or is not one part of the text: a walk renders them.
    /// A block after it with none ends the renders: the next render of the window walks to it.
    fn render_lit(
        &mut self,
        src: &[(String, Mark)],
        out: &mut [Block],
        first: usize,
        end: usize,
    ) -> bool {
        if self.stale.is_none_or(|s| s >= first) || self.is_code() {
            return false;
        }
        let (mut line, mut row) = self.prefix(out, first);
        let (count, mut rendered) = (out.len(), false);
        let mut i = first;
        while i < count && row < end {
            if !out[i].lit(self.width) {
                let Some(block) = self.lit_block(src, &out[i], line) else {
                    return rendered;
                };
                self.changed = self.changed.min(i);
                self.touch(i, count);
                let old = mem::replace(&mut out[i], block);
                self.put_spare(old, src, line);
                rendered = true;
            }
            let n = out[i].src.len();
            (line, row, i) = (
                line + n,
                row + out[i].height() + self.notes_of(line, n),
                i + 1,
            );
        }
        true
    }

    /// The block `b` at the line `line` rendered from the state at its start that the count of the
    /// words found; none when it has no such state or is not one part of the text.
    fn lit_block(&mut self, src: &[(String, Mark)], b: &Block, line: usize) -> Option<Block> {
        let l = b.light.as_ref().filter(|l| l.aligned)?;
        let (at, fenced) = (l.at.clone(), l.fenced);
        let (range, fenced_end) = self.part(src, line, fenced);
        if range.len() != b.src.len() {
            return None;
        }
        let mut block = self.block(&src[range], at);
        (block.fenced, block.fenced_end) = (fenced, fenced_end);
        Some(block)
    }

    /// The blocks of another width or skimmed from the block `first`, before the first block whose
    /// state is not current, wrapped again up to the row `end`; the row where the blocks wrapped
    /// end.
    pub(super) fn rewrap(
        &mut self,
        src: &[(String, Mark)],
        out: &mut [Block],
        first: usize,
        end: usize,
    ) -> usize {
        let (chain, count) = (self.stale.unwrap_or(out.len()).min(out.len()), out.len());
        let (mut line, mut row) = self.prefix(out, first.min(chain));
        for (i, slot) in out.iter_mut().enumerate().take(chain).skip(first) {
            if row >= end {
                break;
            }
            let current = slot.width == self.width && !slot.skimmed;
            if !current {
                self.changed = self.changed.min(i);
                self.touch(i, count);
            }
            let same = current || self.wrap(slot, (src, line));
            (line, row) = (
                line + slot.src.len(),
                row + slot.height() + self.notes_of(line, slot.src.len()),
            );
            if !same {
                self.stale = Some(i + 1);
                break;
            }
        }
        row
    }

    /// The block `slot` wrapped again at the width of the document, or rendered when it was skimmed,
    /// from the state at its start:
    /// false when its state at its end is not the one of before, which a width does not change.
    fn wrap(&mut self, slot: &mut Block, (src, line): (&[(String, Mark)], usize)) -> bool {
        let mut block = self.block(slot.lines(src, line), slot.at.clone());
        (block.fenced, block.fenced_end) = (slot.fenced, slot.fenced_end);
        let old = mem::replace(slot, block);
        let same = old.end == slot.end;
        self.put_spare(old, src, line);
        same
    }

    /// A block whose state is not current above the limit renders, with the blocks after it.
    pub(super) fn render_stale(
        &mut self,
        src: &[(String, Mark)],
        out: &mut Vec<Block>,
        limit: Option<usize>,
    ) {
        while let Some(s) = self.stale.filter(|&s| {
            self.limit_now(limit)
                .is_none_or(|l| self.prefix(out, s).1 < l)
        }) {
            self.stale = self.resume(src, &Change::none(), out, s, limit);
        }
    }
}
