//! The sums of the blocks of a document (D17-5, BUDGET-1): the source line, the row and the words
//! before each block. An update or a render of a window makes them again only from the first block
//! that it changed; the blocks after a walk that stopped at a block that is the same as before keep
//! their sums, shifted by the change.
use super::{Block, Kept, work};
use std::mem;
use std::ops::Range;

/// The sums before a block, and the ones after the last block.
pub(super) type Sums = (usize, usize, usize);

/// What the last update or render of a window changed, for a reader that keeps the rows of the
/// blocks of before (DOC-7, BUDGET-1): the number of the update or render, and the first block that
/// it changed; the blocks before it are the ones of before, at their places. The blocks from `to`
/// are the blocks at the end of before, with no change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Remade {
    pub number: usize,
    pub from: usize,
    pub to: usize,
}

/// The blocks that the updates and renders since the update `anchor` changed, as one change: the
/// blocks before `from` are the ones of then at their places, and so are the last `tail` blocks.
#[derive(Clone, Copy, Debug)]
pub(super) struct Since {
    anchor: usize,
    from: usize,
    tail: usize,
}

/// What one update or one render of a window changed so far in the blocks.
#[derive(Clone, Debug, Default)]
pub(super) struct Pass {
    /// The first block whose sums are not the ones of before: the blocks before it are the same.
    pub(super) dirty: usize,
    /// A walk changed the blocks: their places are not the ones of before.
    walked: bool,
    /// The first block, and the block of before, from which the blocks are the ones of before.
    kept: Option<(usize, usize)>,
    /// The blocks at the end that no walk and no wrap changed: the blocks at the end of before.
    pub(super) tail: usize,
    /// The first block of another width and the first block that is not current, before.
    wrapped: Option<usize>,
    pub(super) stale: Option<usize>,
    resized: bool,
    /// The first and the last block that is not current whose count of words changed.
    counted: Option<(usize, usize)>,
    /// The blocks before the update or the render, and the ones of them that keep a copy of
    /// their lines for the change.
    pub(super) count: usize,
    pub(super) owned: Range<usize>,
    /// The walks skim the parts that start above the source line `skim`, the old row `skim_row`
    /// (D16-8); the block after the last skimmed one, and the rows that the skim added to the rows
    /// above it.
    pub(super) skim: usize,
    pub(super) skim_row: usize,
    pub(super) window: Option<usize>,
    pub(super) shift: isize,
    /// What the last update or render changed, and what all of them changed since a reader took
    /// the rows of the blocks: they outlive the pass.
    pub(super) remade: Remade,
    since: Option<Since>,
}

impl Kept {
    /// An update or a render of a window of the blocks `blocks` starts.
    pub(super) fn begin(&mut self, blocks: usize, resized: bool) {
        self.pass = Pass {
            dirty: blocks,
            tail: blocks,
            count: blocks,
            wrapped: self.wrapped,
            stale: self.stale,
            resized,
            remade: self.pass.remade,
            since: self.pass.since,
            ..Pass::default()
        };
    }

    /// The last update or render of the `count` blocks changed what `remade` names; the change
    /// since the anchor of a reader takes it in, unless it changed no block: no block between its
    /// ends, and as many blocks as before.
    pub(super) fn remade_now(&mut self, remade: Remade, count: usize) {
        self.pass.remade = remade;
        if remade.from < remade.to || count != self.pass.count {
            self.pass.since = self.pass.since.map(|s| Since {
                from: s.from.min(remade.from),
                tail: s.tail.min(count - remade.to),
                ..s
            });
        }
    }

    /// A reader took the rows of the blocks as they are now: `remade_since` names what changes
    /// from here on (BUDGET-1).
    pub fn anchor_rows(&mut self) {
        self.pass.since = Some(Since {
            anchor: self.pass.remade.number,
            from: usize::MAX,
            tail: usize::MAX,
        });
    }

    /// What the updates and renders after the update `number` changed, as one change: the last one
    /// alone, or all of them since the last `anchor_rows` at `number`; none when they are not known.
    /// A reader of the rows of write mode and back keeps the rows of the blocks that stayed
    /// (DOC-7, BUDGET-1).
    pub fn remade_since(&self, number: usize) -> Option<Remade> {
        let r = self.pass.remade;
        if number.wrapping_add(1) == r.number {
            return Some(r);
        }
        let s = self
            .pass
            .since
            .filter(|s| s.anchor == number && number < r.number)?;
        let count = self.blocks.len();
        let from = s.from.min(count);
        Some(Remade {
            number: r.number,
            from,
            to: count.saturating_sub(s.tail).max(from),
        })
    }

    /// The source line and the row where the block `i` of `out` starts: from the sums of the blocks
    /// that are the same as before, and the blocks after them.
    pub(super) fn prefix(&self, out: &[Block], i: usize) -> (usize, usize) {
        if let Some((k, old)) = self.pass.kept.filter(|(k, _)| i > *k) {
            let ((line, row), (l0, r0, _), (l1, r1, _)) = (
                self.prefix(out, k),
                self.offsets.get(old),
                self.offsets.get(i - k + old),
            );
            return (line + l1 - l0, row + r1 - r0);
        }
        let v = self.pass.dirty.min(i);
        let (line, row, _) = self.offsets.get(v);
        out[v..i].iter().fold((line, row), |(l, r), b| {
            (
                l + b.src.len(),
                r + b.height() + self.notes_of(l, b.src.len()),
            )
        })
    }

    /// The block `i` of `count` blocks changed, with no change of the place of the others.
    pub(super) fn touch(&mut self, i: usize, count: usize) {
        self.pass.dirty = self.pass.dirty.min(i);
        self.kept_tail(count.saturating_sub(i + 1));
        if self.pass.kept.is_some_and(|(k, _)| i >= k) {
            self.pass.kept = None;
        }
    }

    /// A walk from the block `from` starts: the places of the blocks after it change.
    pub(super) fn walk_from(&mut self, from: usize) -> bool {
        self.pass.dirty = self.pass.dirty.min(from);
        self.pass.kept = None;
        !mem::replace(&mut self.pass.walked, true)
    }

    /// A walk or a wrap kept no more than the last `blocks` blocks as they were (`Remade::to`).
    pub(super) fn kept_tail(&mut self, blocks: usize) {
        self.pass.tail = self.pass.tail.min(blocks);
    }

    /// The first walk stopped at the block `k`, which is the block `old` of before, as each block
    /// after it.
    pub(super) fn kept_from(&mut self, k: usize, old: usize) {
        self.pass.kept = Some((k, old));
    }

    /// The count of the words of the block `i`, which is not current, changed.
    pub(super) fn counts_changed(&mut self, i: usize) {
        self.pass.counted = Some(
            self.pass
                .counted
                .map_or((i, i), |(a, b)| (a.min(i), b.max(i))),
        );
    }

    /// The blocks from `k`, the blocks from `old` of before, keep their sums, shifted: each of
    /// them counts its words as before, since the first block that is not current is before it
    /// now and before, or is the same block, and no count of their words changed.
    fn shifts(&self, (k, old): (usize, usize)) -> bool {
        let same = match (self.pass.stale, self.stale) {
            (None, None) => true,
            (Some(a), Some(b)) => (a >= old && b >= k && a - old == b - k) || (a <= old && b <= k),
            _ => false,
        };
        same && self.pass.counted.is_none_or(|(_, last)| last < k)
    }

    /// The sums of the blocks `out` from the first block that changed; the first block of another
    /// width before the first one that is not current. The blocks at the end that no walk and no
    /// wrap changed keep their sums, shifted, with no write of each (BUDGET-1). The blocks that
    /// changed, with the first block that stayed after them.
    pub(super) fn sums(&mut self, out: &[Block]) -> Range<usize> {
        let p = &self.pass;
        let tail =
            (p.tail <= out.len().min(p.count)).then(|| (out.len() - p.tail, p.count - p.tail));
        let kept = p.kept.or(tail).filter(|&k| self.shifts(k));
        // The blocks between the first block that is not current before and now count their words
        // otherwise, and so do the blocks whose count changed.
        let moved = [p.stale, self.stale]
            .into_iter()
            .flatten()
            .filter(|_| p.stale != self.stale || kept.is_none());
        let counted = p.counted.map(|(first, _)| first);
        let from = moved
            .chain(counted)
            .fold(p.dirty, usize::min)
            .min(out.len());
        let from = kept.map_or(from, |(k, _)| from.min(k));
        let stale = self.stale.unwrap_or(out.len());
        let end = kept.map_or(out.len(), |(k, _)| k);
        let mut at = self.offsets.get(from);
        work(end - from);
        let made = (from..end).map(|i| {
            let b = &out[i];
            at = (
                at.0 + b.src.len(),
                at.1 + b.height() + self.notes_of(at.0, b.src.len()),
                at.2 + if i < stale { b.word_sum } else { b.count() },
            );
            at
        });
        let made: Vec<Sums> = made.collect();
        match kept {
            Some((k, old)) => {
                let base = self.offsets.get(old);
                self.offsets.splice(from + 1..old + 1, made.into_iter());
                let shift = |now: usize, before: usize| now.wrapping_sub(before);
                self.offsets.shift_from(
                    k + 1,
                    (
                        shift(at.0, base.0),
                        shift(at.1, base.1),
                        shift(at.2, base.2),
                    ),
                );
            }
            None => {
                self.offsets.truncate(from + 1);
                self.offsets.extend(made.into_iter());
            }
        }
        self.wrapped = self.wrapped_in(out);
        let first = from.min(end);
        let remade = Remade {
            number: self.pass.remade.number + 1,
            from: first,
            to: out.len().saturating_sub(self.pass.tail).max(first),
        };
        self.remade_now(remade, out.len());
        let to = (end + 1).min(out.len());
        from.min(to)..to
    }

    /// The place now of the block `i` of before: shifted when the blocks from it are the ones of
    /// before, else the first block that changed when it is after it.
    fn now(&self, i: usize) -> usize {
        match self.pass.kept {
            Some((k, old)) if i >= old => i - old + k,
            _ => i.min(self.pass.dirty),
        }
    }

    /// The first block of another width or skimmed before the first block that is not current: looked for
    /// only from a block that changed, or from one that was of another width or not current.
    fn wrapped_in(&self, out: &[Block]) -> Option<usize> {
        let p = &self.pass;
        let start = [
            p.resized.then_some(0),
            p.wrapped.map(|w| self.now(w)),
            p.stale.map(|s| self.now(s)),
        ]
        .into_iter()
        .flatten()
        .min()?;
        let chain = self.stale.unwrap_or(out.len()).min(out.len());
        (start.min(chain)..chain).find(|&i| out[i].width != self.width || out[i].skimmed)
    }
}
