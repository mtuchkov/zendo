//! The blocks of a document as a view reads them: the place of each block in the source, in the
//! rows and in the words, and the blocks of a window of rows, found by binary search (DOC-10,
//! DOC-17).
use super::*;
use std::ops::Range;

/// Whether the rows of a block are the ones of a new parse (DOC-17).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockState {
    /// Rendered, after blocks that are current.
    Current,
    /// Rendered for an earlier text: its rows wait for a new render.
    Stale,
    /// Not rendered: a row for each source line, its text.
    Raw,
}

/// One block of a document, read only.
#[derive(Clone, Copy, Debug)]
pub struct BlockView<'a> {
    /// The first source line of the block, and its source lines.
    pub line: usize,
    pub lines: usize,
    /// The first row of the block, and its rows.
    pub row: usize,
    pub rows: usize,
    /// The words before the block, and its words.
    pub words_before: usize,
    pub words: usize,
    /// The state of the parse at its start (DOC-16).
    pub at: &'a Parse,
    pub state: BlockState,
    /// Its source lines, its rows as plain text, the row of each source line in the block, the
    /// words of each row, the source line in the block and the char where each row starts, and
    /// whether each row is code (NOTE-28).
    pub src: &'a [(String, Mark)],
    pub text: &'a [String],
    pub line_rows: &'a [usize],
    pub row_words: &'a [usize],
    pub starts: &'a [Option<(usize, usize)>],
    pub code: &'a [bool],
}

impl Kept {
    /// The source line, the row and the words where each block starts, and the ends of the last
    /// block: made again after each update, in a step for each block. The blocks from `stale` on
    /// count the words of their source under the state before them (DOC-17).
    pub(super) fn offsets_of(blocks: &[Block], stale: Option<usize>) -> Vec<(usize, usize, usize)> {
        let stale = stale.unwrap_or(blocks.len());
        let mut out = Vec::with_capacity(blocks.len() + 1);
        out.push((0, 0, 0));
        out.extend(blocks.iter().enumerate().scan((0, 0, 0), |(line, row, words), (i, b)| {
            let n = if i < stale { b.word_sum } else { b.count() };
            (*line, *row, *words) = (*line + b.src.len(), *row + b.text.len(), *words + n);
            Some((*line, *row, *words))
        }));
        out
    }

    /// The blocks of the document.
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    /// The block `i`, none after the last one.
    pub fn view(&self, i: usize) -> Option<BlockView<'_>> {
        let b = self.blocks.get(i)?;
        let ((line, row, words_before), (end, last, words)) = (self.offsets[i], self.offsets[i + 1]);
        let state = match self.stale {
            _ if b.raw => BlockState::Raw,
            Some(s) if i >= s => BlockState::Stale,
            _ if b.width != self.width => BlockState::Stale,
            _ => BlockState::Current,
        };
        let (src, text, line_rows, row_words, starts, code) = (&b.src[..], &b.text[..], &b.rows[..], &b.words[..], &b.starts[..], &b.code[..]);
        Some(BlockView { line, lines: end - line, row, rows: last - row, words_before, words: words - words_before, at: &b.at, state, src, text, line_rows, row_words, starts, code })
    }

    /// The rows and the words of the whole document.
    pub fn totals(&self) -> (usize, usize) {
        self.offsets.last().map_or((0, 0), |(_, rows, words)| (*rows, *words))
    }

    /// The blocks whose rows meet the rows `rows`, with the blocks of no rows between them.
    pub fn blocks_in(&self, rows: Range<usize>) -> Range<usize> {
        let ends = &self.offsets[1..];
        let first = ends.partition_point(|(_, end, _)| *end <= rows.start);
        let last = self.offsets[..self.blocks.len()].partition_point(|(_, row, _)| *row < rows.end);
        first..last.max(first)
    }

    /// The block of the source line `line`, none after the last line.
    pub fn block_of_line(&self, line: usize) -> Option<usize> {
        let i = self.offsets[1..].partition_point(|(end, _, _)| *end <= line);
        (i < self.blocks.len()).then_some(i)
    }

    /// The block that holds the word after the first `words` words, none when the document has
    /// no more words.
    pub fn block_of_word(&self, words: usize) -> Option<usize> {
        let i = self.offsets[1..].partition_point(|(_, _, sum)| *sum <= words);
        (i < self.blocks.len()).then_some(i)
    }
}
