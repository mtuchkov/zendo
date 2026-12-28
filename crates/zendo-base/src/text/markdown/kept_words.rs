//! The words of the blocks that are not current (DOC-17): the parse goes on through their source
//! with no colors of code, split as a new parse splits it, and each block counts the words of the
//! parts that start in it, as their render would. A block keeps its count while the state before
//! it, the split and the width stay. A fence opened above makes them code, with no words.
use super::{Block, Kept, Mark, Opener, Parse, work};
use crate::text::markdown::split::words_from;
use std::{iter, mem};

/// The words of the parts that start in a block, under the state `at` and the split state `fenced`
/// at its start; the states at the end of its last part, and whether that part ends where the block
/// ends. A new width keeps them: only a word longer than a row counts otherwise.
#[derive(Clone, Debug)]
pub(super) struct Light {
    pub(super) at: Parse,
    pub(super) fenced: Option<Opener>,
    words: usize,
    end: Parse,
    fenced_end: Option<Opener>,
    pub(super) aligned: bool,
}

impl Block {
    /// Its words, and the state with no colors at its end, under the state `at` and the split
    /// state `fenced` at its start, when it counted them under the same state (D16-8).
    pub(super) fn words_under(&self, at: &Parse, fenced: Option<Opener>) -> Option<(usize, Parse)> {
        let at = at.light();
        if let Some(l) = self
            .light
            .as_ref()
            .filter(|l| l.aligned && l.fenced == fenced && l.at == at)
        {
            return Some((l.words, l.end.clone()));
        }
        (self.known() && self.fenced == fenced && self.at.light() == at)
            .then(|| (self.word_sum, self.end.light()))
    }

    /// Whether the block is rendered at `width` from the state at its start that the count of the
    /// words found: its rows are the rows of a new parse, also after the first block that is not
    /// current (DOC-17, D16-8).
    pub(super) fn lit(&self, width: usize) -> bool {
        let state = |l: &Light| l.aligned && l.fenced == self.fenced && l.at == self.at.light();
        !self.raw && self.width == width && self.light.as_ref().is_some_and(state)
    }

    /// The words that the sums count for the block while it is not current: of its source under
    /// the state before it, once counted; else of its rows.
    pub(super) fn count(&self) -> usize {
        self.light.as_ref().map_or(self.word_sum, |l| l.words)
    }
}

/// The place of the count in the source: the line where the next part starts, and the states
/// there.
struct Place {
    next: usize,
    at: Parse,
    fenced: Option<Opener>,
}

impl Kept {
    /// The words of the blocks of `out` that are not current, from the text `src` under the state
    /// before them (DOC-17, BUDGET-1); the sums change from the first block whose count changed.
    /// A block that no walk and no wrap changed, whose count stays, ends a run of such blocks:
    /// the count goes on at the next block that changed, or ends when none did.
    pub(super) fn count_tail(&mut self, src: &[(String, Mark)], out: &mut [Block]) {
        let Some(s) = self.stale.filter(|_| !self.is_code()) else {
            return;
        };
        let (at, fenced) = s.checked_sub(1).map_or((self.first.light(), None), |k| {
            (out[k].end.light(), out[k].fenced_end)
        });
        let mut line = self.prefix(out, s).0;
        let mut place = Place {
            next: line,
            at,
            fenced,
        };
        let mut i = s;
        while let Some(b) = out.get_mut(i) {
            work(1);
            let (start, was) = (place.next == line, b.count());
            let kept = b
                .light
                .take()
                .filter(|l| start && l.aligned && l.at == place.at && l.fenced == place.fenced);
            let same = kept.is_some();
            line += b.src.len();
            let light = kept
                .or_else(|| Self::own(b, &place).filter(|_| start))
                .unwrap_or_else(|| self.count_parts(src, &mut place, line, start));
            (place.next, place.at, place.fenced) =
                (place.next.max(line), light.end.clone(), light.fenced_end);
            out[i].light = Some(light);
            if out[i].count() != was {
                self.counts_changed(i);
            }
            i += 1;
            if same {
                match self.next_changed(out, i - 1) {
                    Some(next) if next > i => {
                        (i, line, place) = (
                            next,
                            self.prefix(out, next).0,
                            Self::place_after(&out[next - 1], self.prefix(out, next).0),
                        )
                    }
                    Some(_) => {}
                    None => return,
                }
            }
        }
    }

    /// After the block `i`, whose count stayed and which no walk and no wrap changed, as each
    /// block after it up to the next one that changed: that block, none when no block after it
    /// changed. Each such block counted its words under the state before it at the last count,
    /// which is the state before it now (BUDGET-1).
    fn next_changed(&self, out: &[Block], i: usize) -> Option<usize> {
        let p = &self.pass;
        let tail = out.len().saturating_sub(p.tail);
        // A block that was not current before counted its words at the last count.
        let counted_before = |k: usize| {
            p.stale.is_some_and(|os| {
                if k < p.dirty {
                    k >= os
                } else {
                    k >= tail && k + p.count >= os + out.len()
                }
            })
        };
        if !counted_before(i) {
            return Some(i + 1);
        }
        if i >= tail {
            return None;
        }
        let next = p.dirty.max(i + 1);
        // The state after the blocks between comes from the count of the last of them.
        let aligned = out[next - 1].light.as_ref().is_some_and(|l| l.aligned);
        Some(if next > i + 1 && counted_before(next - 1) && aligned {
            next
        } else {
            i + 1
        })
    }

    /// The place of the count after the block `b`, whose count is of the parts that start in it and
    /// end where it ends, at the line `line`.
    fn place_after(b: &Block, line: usize) -> Place {
        let l = b.light.as_ref().expect("a counted block");
        Place {
            next: line,
            at: l.end.clone(),
            fenced: l.fenced_end,
        }
    }

    /// The words of the rows of the block `b`, when the state before it is the one that it was
    /// rendered from: its source splits and renders the same, so its words are the ones of its
    /// rows, also of an old width, where only a word longer than a row counts otherwise.
    fn own(b: &Block, place: &Place) -> Option<Light> {
        let same = b.known() && b.fenced == place.fenced && b.at.light() == place.at;
        same.then(|| Light {
            at: place.at.clone(),
            fenced: place.fenced,
            words: b.word_sum,
            end: b.end.light(),
            fenced_end: b.fenced_end,
            aligned: true,
        })
    }

    /// The words of the parts of `src` from `place` that start before the line `end`, the end of a
    /// block; `start`: the first part starts where the block starts.
    fn count_parts(
        &mut self,
        src: &[(String, Mark)],
        place: &mut Place,
        end: usize,
        start: bool,
    ) -> Light {
        self.counted += 1;
        let (at, fenced) = (place.at.clone(), place.fenced);
        let mut words = 0;
        while place.next < end {
            let (range, fenced_end) = self.part(src, place.next, place.fenced);
            let (n, after) = words_from(&src[range.clone()], self.width, &place.at);
            (words, place.next, place.at, place.fenced) = (words + n, range.end, after, fenced_end);
        }
        let aligned = start && place.next == end;
        Light {
            at,
            fenced,
            words,
            end: place.at.clone(),
            fenced_end: place.fenced,
            aligned,
        }
    }

    /// The words of each row; a block that is not current has its words on its first row, or on
    /// the next row when it has none.
    pub fn words(&self) -> Vec<usize> {
        let stale = self.stale.unwrap_or(self.blocks.len());
        let mut out: Vec<usize> = self.blocks[..stale]
            .iter()
            .flat_map(|b| b.words.iter().copied())
            .collect();
        let mut carry = 0;
        for b in &self.blocks[stale..] {
            carry += b.count();
            if b.height() > 0 {
                out.push(mem::take(&mut carry));
                out.extend(iter::repeat_n(0, b.height() - 1));
            }
        }
        if let Some(last) = out.last_mut() {
            *last += carry;
        }
        out
    }

    /// The blocks that are not current whose words were counted so far: a test counts the work of
    /// an update (BUDGET-1).
    pub fn counted(&self) -> usize {
        self.counted
    }
}
