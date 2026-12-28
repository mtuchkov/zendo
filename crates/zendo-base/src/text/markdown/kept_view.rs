//! The blocks of a document as a view reads them: the place of each block in the source, in the
//! rows and in the words, and the blocks of a window of rows, found by binary search (DOC-10,
//! DOC-17).
use super::{Annotation, Block, Kept, Mark, Parse, Remade, Row};
use crate::text::rejoin::Cont;
use std::iter;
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
    /// Its source lines, its rows with their inks and no theme (MODEL-7), none when it is not
    /// rendered (`row_text`), the row of each source line in the block, the words of each row, the
    /// source line in the block and the char where each row starts, and whether each row is code
    /// (NOTE-28).
    pub src: &'a [(String, Mark)],
    pub text: &'a [Row],
    pub line_rows: &'a [usize],
    pub row_words: &'a [usize],
    pub starts: &'a [Option<(usize, usize)>],
    pub code: &'a [bool],
    /// The annotations above its first row, and their rows: the first rows of the block (DOC-19).
    pub notes: &'a [Annotation],
    pub above: usize,
}

impl<'a> BlockView<'a> {
    /// The rows `rows` of the block as plain text: the rows of its annotations first; a block that
    /// is not rendered shows its source lines, which it keeps no copy of (DOC-17, DOC-19, DOC-26).
    pub fn row_texts(&self, rows: Range<usize>) -> impl Iterator<Item = &'a str> + use<'a> {
        let notes = self
            .note_rows()
            .skip(rows.start)
            .take(rows.end.min(self.above).saturating_sub(rows.start));
        let own = rows.start.max(self.above) - self.above..rows.end.max(self.above) - self.above;
        let (text, src) = if self.state == BlockState::Raw {
            (&[][..], &self.src[own])
        } else {
            (&self.text[own], &[][..])
        };
        notes
            .chain(text)
            .map(|row| row.text.as_str())
            .chain(src.iter().map(|(l, _)| l.as_str()))
    }

    /// The rows of its annotations, in order.
    pub fn note_rows(&self) -> impl Iterator<Item = &'a Row> + use<'a> {
        self.notes.iter().flat_map(|n| n.rows.iter())
    }
}

impl Kept {
    /// The first row of the first block that is not current: of another width, or with a state
    /// at its start that is not current (DOC-17).
    pub fn stale(&self) -> Option<usize> {
        self.wrapped.or(self.stale).map(|s| self.offsets.get(s).1)
    }

    /// The width of its rows, and the number of its source lines.
    pub fn width(&self) -> usize {
        self.width
    }

    pub fn line_count(&self) -> usize {
        self.src.len()
    }

    /// The blocks of the document.
    pub fn block_count(&self) -> usize {
        self.blocks.len()
    }

    /// The block `i`, none after the last one.
    pub fn view(&self, i: usize) -> Option<BlockView<'_>> {
        let b = self.blocks.get(i)?;
        let ((line, row, words_before), (end, last, words)) =
            (self.offsets.get(i), self.offsets.get(i + 1));
        let state = match self.stale {
            _ if b.raw => BlockState::Raw,
            // A block after the first one that is not current is current when it is rendered
            // from the state at its start that the count of the words found (D16-8).
            Some(s) if i >= s && !b.lit(self.width) => BlockState::Stale,
            _ if b.width != self.width => BlockState::Stale,
            _ => BlockState::Current,
        };
        let (src, text, line_rows, row_words, starts, code) = (
            b.lines(&self.src, line),
            &b.text[..],
            &b.rows[..],
            &b.words[..],
            &b.starts[..],
            &b.code[..],
        );
        let (notes, above) = (
            self.notes_at(line, end - line),
            self.notes_of(line, end - line),
        );
        Some(BlockView {
            line,
            lines: end - line,
            row,
            rows: last - row,
            words_before,
            words: words - words_before,
            at: &b.at,
            state,
            src,
            text,
            line_rows,
            row_words,
            starts,
            code,
            notes,
            above,
        })
    }

    /// The place of the row `row` in a block that is current or not rendered: its source line, and
    /// the rows from the first row of that line to it, negative on a row above the first line of
    /// the block (a border); none in a block whose rows wait for a new render. A render of other
    /// blocks keeps the place, so a view that keeps it keeps its text (D22-1, D22-2).
    pub fn place_of_row(&self, row: usize) -> Option<(usize, isize)> {
        let v = self
            .view(self.blocks_in(row..row + 1).start)
            .filter(|v| v.state != BlockState::Stale && (v.row..v.row + v.rows).contains(&row))?;
        let k = v
            .line_rows
            .partition_point(|r| v.row + v.above + r <= row)
            .saturating_sub(1);
        let first = v.row + v.above + v.line_rows.get(k)?;
        Some((v.line + k, row as isize - first as isize))
    }

    /// The row of the place `(line, by)`: `by` rows from the first row of the source line `line`,
    /// within the rows of that line, or above it in its block (D22-1, D22-2).
    pub fn row_of_place(&self, (line, by): (usize, isize)) -> Option<usize> {
        let v = self.view(self.block_of_line(line)?)?;
        let k = line - v.line;
        let first = v.row + v.above + v.line_rows.get(k)?;
        let end = v
            .line_rows
            .get(k + 1)
            .map_or(v.row + v.rows, |r| v.row + v.above + r);
        Some(
            first
                .saturating_add_signed(by)
                .clamp(v.row, end.saturating_sub(1).max(first)),
        )
    }

    /// The rows and the words of the whole document.
    pub fn totals(&self) -> (usize, usize) {
        self.offsets
            .last()
            .map_or((0, 0), |(_, rows, words)| (rows, words))
    }

    /// The blocks whose rows meet the rows `rows`, with the blocks of no rows between them.
    pub fn blocks_in(&self, rows: Range<usize>) -> Range<usize> {
        let first = self
            .offsets
            .search(1..self.offsets.len(), |(_, end, _)| *end <= rows.start);
        let last = self
            .offsets
            .search(0..self.blocks.len(), |(_, row, _)| *row < rows.end);
        first..last.max(first)
    }

    /// The block of the source line `line`, none after the last line.
    pub fn block_of_line(&self, line: usize) -> Option<usize> {
        let i = self
            .offsets
            .search(1..self.offsets.len(), |(end, _, _)| *end <= line);
        (i < self.blocks.len()).then_some(i)
    }

    /// The block that holds the word after the first `words` words, none when the document has
    /// no more words.
    pub fn block_of_word(&self, words: usize) -> Option<usize> {
        let i = self
            .offsets
            .search(1..self.offsets.len(), |(_, _, sum)| *sum <= words);
        (i < self.blocks.len()).then_some(i)
    }

    /// The rows as plain text, with no copy.
    pub fn text_rows(&self) -> impl DoubleEndedIterator<Item = &String> + Clone {
        self.text_rows_in(0..self.blocks.len())
    }

    /// The rows of the blocks `blocks` as plain text, with no copy.
    pub fn text_rows_in(
        &self,
        blocks: Range<usize>,
    ) -> impl DoubleEndedIterator<Item = &String> + Clone {
        let src = &self.src;
        self.blocks[blocks.clone()]
            .iter()
            .zip(self.offsets.range(blocks))
            .flat_map(move |(b, (line, _, _))| {
                let raw = if b.raw { b.lines(src, line) } else { &[] };
                let notes = self
                    .notes_at(line, b.src.len())
                    .iter()
                    .flat_map(|n| n.rows.iter());
                notes
                    .chain(&b.text)
                    .map(|row| &row.text)
                    .chain(raw.iter().map(|(l, _)| l))
            })
    }

    /// The rows as plain text.
    pub fn text(&self) -> Vec<String> {
        self.text_rows().cloned().collect()
    }

    /// The row of each source line.
    pub fn rows(&self) -> Vec<usize> {
        self.rows_in(0..self.blocks.len()).collect()
    }

    /// The row of each source line of the blocks `blocks`.
    pub fn rows_in(&self, blocks: Range<usize>) -> impl Iterator<Item = usize> + '_ {
        self.blocks[blocks.clone()]
            .iter()
            .zip(self.offsets.range(blocks))
            .flat_map(|(b, (line, first, _))| {
                let first = first + self.notes_of(line, b.src.len());
                b.rows.iter().map(move |r| r + first)
            })
    }

    /// The source line and the row where the block `i` starts; the ends of the last block after it.
    pub fn start_of(&self, i: usize) -> (usize, usize) {
        let (line, row, _) = self.offsets.get(i.min(self.blocks.len()));
        (line, row)
    }

    /// The rows of the block `i`, with one search of its annotations: as `text_rows_in`,
    /// `code_rows_in`, `note_rows_in`, `rows_in` and `cont_rows_in` of the block (DOC-19,
    /// BUDGET-1).
    #[allow(clippy::type_complexity)]
    pub fn block_rows(
        &self,
        i: usize,
    ) -> (
        impl Iterator<Item = &String>,
        impl Iterator<Item = bool> + '_,
        impl Iterator<Item = bool>,
        impl Iterator<Item = usize> + '_,
        impl Iterator<Item = Option<Cont>> + '_,
    ) {
        let (b, (line, first, _)) = (&self.blocks[i], self.offsets.get(i));
        let notes = self.notes_at(line, b.src.len());
        let above: usize = notes.iter().map(|n| n.rows.len()).sum();
        let raw = if b.raw { b.lines(&self.src, line) } else { &[] };
        let text = notes
            .iter()
            .flat_map(|n| n.rows.iter())
            .chain(&b.text)
            .map(|row| &row.text)
            .chain(raw.iter().map(|(l, _)| l));
        let code = iter::repeat_n(false, above).chain(b.code.iter().copied());
        let note = iter::repeat_n(true, above).chain(iter::repeat_n(false, b.height()));
        (
            text,
            code,
            note,
            b.rows.iter().map(move |r| r + first + above),
            conts_of(b, above, raw.len()),
        )
    }

    /// What the last update or render of a window changed (DOC-7).
    pub fn remade(&self) -> Remade {
        self.pass.remade
    }

    /// The source line and the char where each row starts (write mode, NOTE-31).
    pub fn starts(&self) -> Vec<Option<(usize, usize)>> {
        let mut first = 0;
        let mut out = Vec::new();
        for b in &self.blocks {
            out.extend(iter::repeat_n(None, self.notes_of(first, b.src.len())));
            out.extend(
                b.starts
                    .iter()
                    .map(|s| s.map(|(line, ch)| (line + first, ch))),
            );
            first += b.src.len();
        }
        out
    }

    /// Whether each row is code (NOTE-28).
    pub fn code_rows(&self) -> Vec<bool> {
        self.code_rows_in(0..self.blocks.len()).collect()
    }

    /// Whether each row of the blocks `blocks` is code (NOTE-28).
    pub fn code_rows_in(&self, blocks: Range<usize>) -> impl Iterator<Item = bool> + '_ {
        let notes = self
            .offsets
            .range(blocks.clone())
            .zip(&self.blocks[blocks.clone()])
            .map(|((line, _, _), b)| self.notes_of(line, b.src.len()));
        self.blocks[blocks]
            .iter()
            .zip(notes)
            .flat_map(|(b, above)| iter::repeat_n(false, above).chain(b.code.iter().copied()))
    }

    /// How each row of the blocks `blocks` continues the row above it (PANES-70): a row of an
    /// annotation or of a block that is not rendered starts a line.
    pub fn cont_rows_in(&self, blocks: Range<usize>) -> impl Iterator<Item = Option<Cont>> + '_ {
        let src = &self.src;
        self.blocks[blocks.clone()]
            .iter()
            .zip(self.offsets.range(blocks))
            .flat_map(move |(b, (line, _, _))| {
                let raw = if b.raw { b.lines(src, line).len() } else { 0 };
                conts_of(b, self.notes_of(line, b.src.len()), raw)
            })
    }
}

/// How each row of the block `b` continues the row above it, under `above` rows of annotations and
/// with `raw` rows of source lines after its rows (PANES-70).
fn conts_of(b: &Block, above: usize, raw: usize) -> impl Iterator<Item = Option<Cont>> + '_ {
    iter::repeat_n(None, above)
        .chain(b.text.iter().map(|row| row.cont))
        .chain(iter::repeat_n(None, raw))
}
