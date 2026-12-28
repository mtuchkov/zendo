//! The skim of a gap (D16-8): the blocks that are not current between the first of them and the
//! rows that must be current get the state of a new parse at their start and their words, with no
//! wrap kept and no style, so that only the rows that must be current render, from the state of a
//! new parse (DOC-9, DOC-17, DOC-25). A later scroll renders the skimmed blocks from their states.
use super::split::skim_from;
use super::{Block, BlockState, Change, Kept, Mark, Opener, Parse};
use crate::text::code::lang_of;
use crate::text::markdown::plain;
use std::mem;
use std::path::Path;

impl Block {
    /// Whether the states at its start and at its end are the ones of a parse: rendered or skimmed.
    pub(super) fn known(&self) -> bool {
        !self.raw || self.skimmed
    }

    /// The lines `part` not rendered, with the states `at` at their start and `end` at their end and
    /// their `words`: a row for each line, its text; the words on the first row (D16-8).
    fn skimmed(
        part: &[(String, Mark)],
        (at, end): (&Parse, Parse),
        words: usize,
        width: usize,
    ) -> Block {
        let mut b = Block::raw(part, at, width);
        b.skim(end, words);
        b
    }

    /// The block, not rendered, gets the state `end` at its end and its `words`.
    fn skim(&mut self, end: Parse, words: usize) {
        self.words.iter_mut().for_each(|n| *n = 0);
        if let Some(first) = self.words.first_mut() {
            *first = words;
        }
        (self.end, self.word_sum, self.skimmed, self.light) = (end, words, true, None);
    }
}

impl Kept {
    /// The next update skims the blocks that are not current above the row `row`, the top of the
    /// rows that must be current, so that only those rows render (D16-8).
    pub fn skim_above(&mut self, row: usize) {
        self.skim_row = Some(row);
    }

    /// An update of `change` skims above the row that `skim_above` named, and above the block of
    /// the change, which renders.
    pub(super) fn skim_before(&mut self, change: &Change) {
        let Some(row) = self.skim_row.take() else {
            return;
        };
        let line = change.same().saturating_sub(1);
        let changed = self
            .offsets
            .search(1..self.offsets.len(), |(end, _, _)| *end <= line);
        self.skim_to(self.blocks_in(row..row + 1).start.min(changed));
    }

    /// The walks of this update or render of a window skim the parts that start above the block `i`
    /// of the old blocks.
    pub(super) fn skim_to(&mut self, i: usize) {
        let (line, row, _) = self.offsets.get(i.min(self.offsets.len() - 1));
        (self.pass.skim, self.pass.skim_row) = (line, row);
    }

    /// Whether a walk skims the part that starts at the line `line`.
    pub(super) fn skims(&self, line: usize) -> bool {
        line < self.pass.skim
    }

    /// The limit of rows `limit` of the old rows, moved by what the skim of the gap above changed in
    /// the rows: the window keeps its size.
    pub(super) fn limit_now(&self, limit: Option<usize>) -> Option<usize> {
        limit.map(|l| l.saturating_add_signed(self.pass.shift))
    }

    /// The part `part` with the state `at` and the split state `fenced` at its start, the block
    /// `place` of the walk at the row `row`, with no render: from the blocks of earlier texts (DOC-26), else skimmed,
    /// with the words that the old block `old` of the same lines counted under the same state.
    pub(super) fn skim_part(
        &mut self,
        part: &[(String, Mark)],
        (at, fenced): (&Parse, Option<Opener>),
        (place, row): (usize, usize),
        old: Option<Block>,
    ) -> Block {
        let block = match self.spared(part, at) {
            Some(b) => {
                // The old block has the lines of the part.
                old.into_iter().for_each(|o| self.put_spare(o, part, 0));
                b
            }
            None => {
                let (words, end) = skim_from(
                    part,
                    self.width,
                    at,
                    old.as_ref().and_then(|b| b.words_under(at, fenced)),
                );
                match old {
                    Some(mut b) if b.raw => {
                        (b.at, b.width) = (at.clone(), self.width);
                        b.skim(end, words);
                        b
                    }
                    old => {
                        old.into_iter().for_each(|o| self.put_spare(o, part, 0));
                        Block::skimmed(part, (at, end), words, self.width)
                    }
                }
            }
        };
        // The window starts after it: the rows of the gap may be fewer or more than before.
        self.pass.window = Some(place + 1);
        self.pass.shift = (row + block.height()) as isize - self.pass.skim_row as isize;
        block
    }

    /// Each block that is not current gets its state and its words with no render: in a code file
    /// a jump then renders only its window (DOC-8, D16-8). Nothing is highlighted (DOC-3).
    pub fn skim_rest(&mut self) {
        let src = mem::take(&mut self.src);
        let mut out = mem::take(&mut self.blocks);
        self.begin(out.len(), false);
        (self.pass.skim, self.changed) = (usize::MAX, usize::MAX);
        self.render_stale(&src, &mut out, None);
        self.finish(&src, out);
        self.src = src;
    }

    /// The blocks of the open of `body`, the text of the file `path` at `width`, as the runtime
    /// makes them (DOC-9): a code file with `code` keeps the state of each line, and only the
    /// blocks of the screen of `height` rows render, with its `lead` rows above the source line
    /// `line` and the `margin` rows below it.
    pub fn opened(
        path: &Path,
        body: &str,
        (code, width): (bool, usize),
        line: usize,
        (height, lead, margin): (usize, usize, usize),
    ) -> Kept {
        let start = if code {
            Kept::code(&lang_of(path))
        } else {
            Kept::new(true)
        };
        let mut kept = start.named(path);
        let lead = lead.min(height);
        kept.open(
            &plain(body),
            width,
            line,
            (height + lead, height + margin - lead),
        );
        kept
    }

    /// The document `src` at `width` as its open makes it (DOC-9): only the blocks of the rows
    /// `rows.0` above and `rows.1` below the row of the source line `line` render; the blocks above
    /// them are skimmed, and the other ones keep their source as rows, with the words of a new parse.
    /// In a code file each line gets its state, with no highlight (DOC-3).
    pub fn open(
        &mut self,
        src: &[(String, Mark)],
        width: usize,
        line: usize,
        (above, below): (usize, usize),
    ) {
        self.update(src, width, Some(0));
        let row = self.row_of_line(line);
        // The open skims the blocks above its window: a later window above it renders from their
        // states, and an update that renders up to a limit from the top does not render them.
        self.window(row.saturating_sub(above)..row + below, false);
        if self.is_code() {
            self.skim_rest();
        }
    }

    /// The row of the source line `line`, of the last line after the end: in a code file, where a
    /// rendered block of more lines is a comment, the row of the line in its block (FILES-121).
    pub fn row_of_line(&self, line: usize) -> usize {
        let line = line.min(self.src.len().saturating_sub(1));
        let Some(v) = self.block_of_line(line).and_then(|i| self.view(i)) else {
            return 0;
        };
        let own = v.state == BlockState::Raw || self.is_code();
        v.row
            + v.above
            + if own {
                v.line_rows.get(line - v.line).copied().unwrap_or(0)
            } else {
                0
            }
    }
}
