//! The blocks of a document as a view reads them: the place of each block in the source and in the
//! rows, and the blocks of a window of rows, found by binary search (DOC-10, DOC-17).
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
    /// The state of the parse at its start (DOC-16).
    pub at: &'a Parse,
    pub state: BlockState,
}

impl Kept {
    /// The source line and the row where each block starts, and the ends of the last block: made
    /// again after each update, in a step for each block.
    pub(super) fn offsets_of(blocks: &[Block]) -> Vec<(usize, usize)> {
        let mut out = Vec::with_capacity(blocks.len() + 1);
        out.push((0, 0));
        out.extend(blocks.iter().scan((0, 0), |(line, row), b| {
            (*line, *row) = (*line + b.src.len(), *row + b.text.len());
            Some((*line, *row))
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
        let ((line, row), (end, last)) = (self.offsets[i], self.offsets[i + 1]);
        let state = match self.stale {
            _ if b.raw => BlockState::Raw,
            Some(s) if i >= s => BlockState::Stale,
            _ => BlockState::Current,
        };
        Some(BlockView { line, lines: end - line, row, rows: last - row, at: &b.at, state })
    }

    /// The blocks whose rows meet the rows `rows`, with the blocks of no rows between them.
    pub fn blocks_in(&self, rows: Range<usize>) -> Range<usize> {
        let ends = &self.offsets[1..];
        let first = ends.partition_point(|(_, end)| *end <= rows.start);
        let last = self.offsets[..self.blocks.len()].partition_point(|(_, row)| *row < rows.end);
        first..last.max(first)
    }

    /// The block of the source line `line`, none after the last line.
    pub fn block_of_line(&self, line: usize) -> Option<usize> {
        let i = self.offsets[1..].partition_point(|(end, _)| *end <= line);
        (i < self.blocks.len()).then_some(i)
    }
}
