//! The annotations of a document (DOC-19): rows with no source above the block of a source line,
//! counted in the rows of the blocks, so that each map of rows, the moves, the fit and the view
//! count them. They shift with their lines on an edit. A document of write mode hides them.
use super::*;
use std::ops::Range;

/// An annotation: rows with no source above the source line `line`, with no theme (DOC-19), and
/// the message that a click on it gives, as data of its source (DOC-23). Its rows are its size:
/// a reserved annotation has rows with no text (DOC-20).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Annotation {
    pub line: usize,
    pub rows: Vec<Row>,
    pub click: u64,
}

/// The annotations of a document, sorted by line, and whether they show.
#[derive(Clone, Debug)]
pub(super) struct Notes {
    all: Vec<Annotation>,
    on: bool,
}

impl Default for Notes {
    fn default() -> Self {
        Notes { all: Vec::new(), on: true }
    }
}

impl Notes {
    /// The annotations of the source lines `lines`, which show above their block.
    fn of(&self, lines: Range<usize>) -> &[Annotation] {
        if !self.on || self.all.is_empty() {
            return &[];
        }
        let from = self.all.partition_point(|n| n.line < lines.start);
        let to = from + self.all[from..].partition_point(|n| n.line < lines.end);
        &self.all[from..to]
    }

    /// The rows of the annotations of the source lines `lines`.
    fn rows(&self, lines: Range<usize>) -> usize {
        self.of(lines).iter().map(|n| n.rows.len()).sum()
    }
}

impl Kept {
    /// The rows of the annotations above the block of the `len` source lines from `line`.
    pub(super) fn notes_of(&self, line: usize, len: usize) -> usize {
        self.notes.rows(line..line + len)
    }

    /// The annotations above the block of the `len` source lines from `line`.
    pub(super) fn notes_at(&self, line: usize, len: usize) -> &[Annotation] {
        self.notes.of(line..line + len)
    }

    /// The annotations of the document, sorted by line, also while they do not show.
    pub fn annotations(&self) -> &[Annotation] {
        &self.notes.all
    }

    /// The annotation of the row `row`, none on a row of text.
    pub fn annotation_at(&self, row: usize) -> Option<&Annotation> {
        let v = self.view(self.blocks_in(row..row + 1).start)?;
        let mut k = row.checked_sub(v.row).filter(|k| *k < v.above)?;
        v.notes.iter().find(|n| {
            let inside = k < n.rows.len();
            k = k.saturating_sub(n.rows.len());
            inside
        })
    }

    /// Whether each row of the blocks `blocks` is a row of an annotation.
    pub fn note_rows_in(&self, blocks: Range<usize>) -> impl Iterator<Item = bool> + '_ {
        self.blocks[blocks.clone()].iter().zip(&self.offsets[blocks]).flat_map(|(b, (line, _, _))| {
            let above = self.notes_of(*line, b.src.len());
            std::iter::repeat_n(true, above).chain(std::iter::repeat_n(false, b.height()))
        })
    }

    /// The annotations of the document are `all` now (DOC-19): the sums of the blocks after the
    /// first block whose rows changed move, and those blocks are the change of the rows
    /// (`Remade`). For each annotation that changed its size, the old row after it and the rows
    /// that it gained (DOC-21).
    pub fn annotate(&mut self, mut all: Vec<Annotation>) -> Vec<(usize, isize)> {
        all.sort_by_key(|n| n.line);
        let old = std::mem::replace(&mut self.notes.all, all);
        let lines = old.iter().chain(&self.notes.all).map(|n| n.line);
        let mut blocks: Vec<usize> = lines.filter_map(|line| self.block_of_line(line)).collect();
        blocks.sort_unstable();
        blocks.dedup();
        let before = Notes { all: old, on: self.notes.on };
        let moved = |i: usize| {
            let (line, end) = (self.offsets[i].0, self.offsets[i + 1].0);
            (before.of(line..end) != self.notes.of(line..end)).then(|| (i, before.rows(line..end), self.notes.rows(line..end)))
        };
        let changed: Vec<(usize, usize, usize)> = blocks.into_iter().filter_map(moved).collect();
        let shifts = changed.iter().filter(|(_, a, b)| a != b).map(|&(i, a, b)| (self.offsets[i].1 + a, b as isize - a as isize)).collect();
        self.restack(changed.first().map(|c| c.0), changed.last().map_or(0, |c| c.0 + 1));
        shifts
    }

    /// The annotations show, or not: write mode hides them (DOC-19).
    pub fn show_annotations(&mut self, on: bool) {
        if self.notes.on != on {
            self.notes.on = on;
            let any = !self.notes.all.is_empty();
            self.restack(any.then_some(0), self.blocks.len());
        }
    }

    /// The sums of the blocks from the block `from` are made again, and the blocks `from..to` are
    /// the change of the rows: the blocks from `to` are the ones of before, with their rows.
    fn restack(&mut self, from: Option<usize>, to: usize) {
        let Some(from) = from else { return };
        let mut row = self.offsets[from].1;
        for i in from..self.blocks.len() {
            let (b, line) = (&self.blocks[i], self.offsets[i].0);
            row += b.height() + self.notes.rows(line..line + b.src.len());
            self.offsets[i + 1].1 = row;
        }
        self.changed = from;
        let r = self.pass.remade;
        self.pass.remade = Remade { number: r.number + 1, from, to: to.max(from) };
    }

    /// The source line of each annotation after the change `change` of the lines: shifted with its
    /// line; one in the lines that changed stays at its offset in the new lines, or goes to the
    /// line after them.
    pub(super) fn shift_notes(&mut self, change: &Change) {
        let (same, old_end, new_end) = (change.same(), change.old_end, change.new_end);
        if same == old_end && same == new_end {
            return;
        }
        self.edits += 1;
        for n in &mut self.notes.all {
            n.line = if n.line >= old_end { n.line - old_end + new_end } else if n.line >= same { same + (n.line - same).min(new_end - same) } else { n.line };
        }
    }

    /// The version of the text: the changes of its lines so far (DOC-24).
    pub fn edits(&self) -> u64 {
        self.edits
    }
}

#[cfg(test)]
#[path = "kept_notes_tests.rs"]
mod tests;
