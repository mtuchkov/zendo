//! The source lines of a block (D21-2): the source of the document holds them once. A block in the
//! document keeps only their count; a block keeps a copy of its own while it is out of the
//! document, in the store of the blocks of earlier texts (DOC-26), and while an edit replaces the
//! lines around it, which the walk of the edit compares.
use super::{Block, Change, Kept, Mark};
use std::ops::Range;

/// The source lines of a block.
#[derive(Clone, Debug)]
pub(super) enum Lines {
    /// The lines of the source of the document where the block is, this many.
    At(usize),
    /// A copy of its lines.
    Own(Vec<(String, Mark)>),
}

impl Lines {
    pub(super) fn len(&self) -> usize {
        match self {
            Lines::At(n) => *n,
            Lines::Own(lines) => lines.len(),
        }
    }
}

impl Block {
    /// The rows of the block: a block that is not rendered has a row for each source line, and
    /// keeps no row of its own (DOC-17, DOC-26).
    pub(super) fn height(&self) -> usize {
        if self.raw {
            self.src.len()
        } else {
            self.text.len()
        }
    }

    /// Its source lines: its copy, else the lines of the source `src` from the line `line`, where
    /// the block is; none when the source has no such lines.
    pub(super) fn lines<'a>(
        &'a self,
        src: &'a [(String, Mark)],
        line: usize,
    ) -> &'a [(String, Mark)] {
        match &self.src {
            Lines::Own(lines) => lines,
            Lines::At(n) => src.get(line..line + n).unwrap_or_default(),
        }
    }

    /// The block keeps a copy of its lines, the lines of `src` from the line `line`.
    pub(super) fn own(&mut self, src: &[(String, Mark)], line: usize) {
        if let Lines::At(_) = self.src {
            self.src = Lines::Own(self.lines(src, line).to_vec());
        }
    }
}

impl Kept {
    /// Whether the old line before the change `c` and the old line after it are the lines of
    /// `lines` at their places: a change that an editor names leaves out no changed line next to it.
    pub(super) fn edges_same(&self, c: &Change, lines: &[String]) -> bool {
        let before = c
            .same()
            .checked_sub(1)
            .is_none_or(|i| self.src[i].0 == lines[i]);
        before
            && self
                .src
                .get(c.old_end)
                .zip(lines.get(c.new_end))
                .is_none_or(|((a, _), b)| a == b)
    }

    /// Before the change `change` replaces the lines of the source: each block with a line in it,
    /// or with the line before it or after it, keeps a copy of its lines.
    /// The blocks that keep a copy.
    pub(super) fn own_changed(&mut self, change: &Change) -> Range<usize> {
        let (first, end) = (change.same().saturating_sub(1), change.old_end + 1);
        let from = self
            .offsets
            .search(1..self.offsets.len(), |(line, _, _)| *line <= first);
        let (blocks, src) = (&mut self.blocks, &self.src);
        let mut owned = from..from;
        for (b, (line, _, _)) in blocks
            .iter_mut()
            .zip(self.offsets.range(0..self.offsets.len()))
            .skip(from)
            .take_while(|(_, (line, _, _))| *line < end)
        {
            b.own(src, line);
            owned.end += 1;
        }
        owned
    }

    /// The blocks that kept a copy of their lines for the change and that the walk did not pass,
    /// at their places now, keep none: the sums of the blocks at the end do not pass them
    /// (BUDGET-1).
    pub(super) fn share_owned(&self, blocks: &mut [Block]) {
        let p = &self.pass;
        let tail = p.count.saturating_sub(p.tail);
        let now = |j: usize| {
            if j < p.dirty {
                Some(j)
            } else {
                (j >= tail).then(|| j + blocks.len() - p.count)
            }
        };
        let owned: Vec<usize> = p.owned.clone().filter_map(now).collect();
        for i in owned {
            if let Some(b) = blocks.get_mut(i) {
                b.src = Lines::At(b.src.len());
            }
        }
    }

    /// The blocks `blocks` are in the source again: their lines are the ones of the source where
    /// they are, and they keep no copy.
    pub(super) fn share(blocks: &mut [Block], range: Range<usize>) {
        for b in &mut blocks[range] {
            b.src = Lines::At(b.src.len());
        }
    }
}
