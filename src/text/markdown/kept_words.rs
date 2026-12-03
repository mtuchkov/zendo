//! The words of the blocks that are not current (DOC-17): the parse goes on through their source
//! with no colors of code, split as a new parse splits it, and each block counts the words of the
//! parts that start in it, as their render would. A block keeps its count while the state before
//! it, the split and the width stay. A fence opened above makes them code, with no words.
use super::*;
use crate::text::markdown::split::words_from;

/// The words of the parts that start in a block, under the state `at` and the split state `fenced`
/// at its start; the states at the end of its last part, and whether that part ends where the block
/// ends. A new width keeps them: only a word longer than a row counts otherwise.
#[derive(Clone, Debug)]
pub(super) struct Light {
    at: Parse,
    fenced: bool,
    words: usize,
    end: Parse,
    fenced_end: bool,
    aligned: bool,
}

impl Block {
    /// Its words, and the state with no colors at its end, under the state `at` and the split
    /// state `fenced` at its start, when it counted them under the same state (D16-8).
    pub(super) fn words_under(&self, at: &Parse, fenced: bool) -> Option<(usize, Parse)> {
        let at = at.light();
        if let Some(l) = self.light.as_ref().filter(|l| l.aligned && l.fenced == fenced && l.at == at) {
            return Some((l.words, l.end.clone()));
        }
        (self.known() && self.fenced == fenced && self.at.light() == at).then(|| (self.word_sum, self.end.light()))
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
    fenced: bool,
}

impl Kept {
    /// The words of the blocks of `out` that are not current, from the text `src` under the state
    /// before them (DOC-17, BUDGET-1); the sums change from the first block whose count changed.
    pub(super) fn count_tail(&mut self, src: &[(String, Mark)], out: &mut [Block]) {
        let Some(s) = self.stale.filter(|_| !self.is_code()) else { return };
        let (at, fenced) = s.checked_sub(1).map_or((self.first.light(), false), |k| (out[k].end.light(), out[k].fenced_end));
        let mut line = self.prefix(out, s).0;
        let mut place = Place { next: line, at, fenced };
        for (i, b) in out.iter_mut().enumerate().skip(s) {
            let (start, was) = (place.next == line, b.count());
            let kept = b.light.take().filter(|l| start && l.aligned && l.at == place.at && l.fenced == place.fenced);
            line += b.src.len();
            let light = kept.or_else(|| Self::own(b, &place).filter(|_| start)).unwrap_or_else(|| self.count_parts(src, &mut place, line, start));
            (place.next, place.at, place.fenced) = (place.next.max(line), light.end.clone(), light.fenced_end);
            b.light = Some(light);
            if b.count() != was {
                self.counts_changed(i);
            }
        }
    }

    /// The words of the rows of the block `b`, when the state before it is the one that it was
    /// rendered from: its source splits and renders the same, so its words are the ones of its
    /// rows, also of an old width, where only a word longer than a row counts otherwise.
    fn own(b: &Block, place: &Place) -> Option<Light> {
        let same = b.known() && b.fenced == place.fenced && b.at.light() == place.at;
        same.then(|| Light { at: place.at.clone(), fenced: place.fenced, words: b.word_sum, end: b.end.light(), fenced_end: b.fenced_end, aligned: true })
    }

    /// The words of the parts of `src` from `place` that start before the line `end`, the end of a
    /// block; `start`: the first part starts where the block starts.
    fn count_parts(&mut self, src: &[(String, Mark)], place: &mut Place, end: usize, start: bool) -> Light {
        self.counted += 1;
        let (at, fenced) = (place.at.clone(), place.fenced);
        let mut words = 0;
        while place.next < end {
            let (range, fenced_end) = self.part(src, place.next, place.fenced);
            let (n, after) = words_from(&src[range.clone()], self.width, &place.at);
            (words, place.next, place.at, place.fenced) = (words + n, range.end, after, fenced_end);
        }
        let aligned = start && place.next == end;
        Light { at, fenced, words, end: place.at.clone(), fenced_end: place.fenced, aligned }
    }

    /// The words of each row; a block that is not current has its words on its first row, or on
    /// the next row when it has none.
    pub fn words(&self) -> Vec<usize> {
        let stale = self.stale.unwrap_or(self.blocks.len());
        let mut out: Vec<usize> = self.blocks[..stale].iter().flat_map(|b| b.words.iter().copied()).collect();
        let mut carry = 0;
        for b in &self.blocks[stale..] {
            carry += b.count();
            if !b.text.is_empty() {
                out.push(std::mem::take(&mut carry));
                out.extend(std::iter::repeat_n(0, b.text.len() - 1));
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
