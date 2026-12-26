//! The annotations of a document (DOC-19): rows with no source above the block of a source line,
//! counted in the rows of the blocks, so that each map of rows, the moves, the fit and the view
//! count them. They shift with their lines on an edit, and go with the lines that it takes away. A
//! document of write mode hides them.
use super::{Change, Kept, Mark, Remade, Row};
use std::ops::Range;
use std::{iter, mem};

/// An annotation: rows with no source above the source line `line`, with no theme (DOC-19), and
/// the message that a click on it gives, as data of its source (DOC-23): none for a place that
/// waits for its content. Its rows are its size: a reserved place has rows with no text (DOC-20).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Annotation {
    pub line: usize,
    pub rows: Vec<Row>,
    pub click: Option<u64>,
    /// A place that the structure reserved: it keeps its size (DOC-20).
    reserved: bool,
}

impl Annotation {
    /// The annotation of a source with the rows `rows` above the line `line`, and the message
    /// `click` of a click on it (DOC-23).
    pub fn new(line: usize, rows: Vec<Row>, click: u64) -> Self {
        Annotation {
            line,
            rows,
            click: Some(click),
            reserved: false,
        }
    }

    /// The place of `size` rows above the line `line` that the structure knows: its rows are
    /// there, empty, until its content comes (DOC-20).
    fn place(line: usize, size: usize) -> Self {
        Annotation {
            line,
            rows: vec![Row::default(); size],
            click: None,
            reserved: true,
        }
    }

    /// The annotation at the line of `new` after `new` came, from `old` there before, and the rows
    /// that it gained; none when nothing changed. A reserved place keeps its size and is not
    /// reserved again (DOC-20); another annotation takes the size of its content, and goes when it
    /// has no rows (DOC-21).
    fn settle(old: Option<Annotation>, mut new: Annotation) -> (Option<Annotation>, Option<isize>) {
        let size = old.as_ref().map_or(0, |o| o.rows.len());
        let settled = match old {
            Some(old) if new.reserved => return (Some(old), None),
            Some(old) if old.reserved => {
                new.rows.resize(size, Row::default());
                Some(Annotation {
                    reserved: true,
                    ..new
                })
            }
            None if new.rows.is_empty() => return (None, None),
            _ => Some(new).filter(|n| !n.rows.is_empty()),
        };
        let gained = settled.as_ref().map_or(0, |n| n.rows.len()) as isize - size as isize;
        (settled, Some(gained))
    }
}

/// The annotations of a document, sorted by line, one for each line at most, and whether they
/// show; the blocks whose annotations the last change of them changed, with the rows that each
/// gained, and the number of that change (`Remade::number`).
#[derive(Clone, Debug)]
pub(super) struct Notes {
    all: Vec<Annotation>,
    on: bool,
    changed: (usize, Vec<(usize, isize)>),
}

impl Default for Notes {
    fn default() -> Self {
        Notes {
            all: Vec::new(),
            on: true,
            changed: (usize::MAX, Vec::new()),
        }
    }
}

/// A count of new annotations up to which each one finds its place by a binary search; more are
/// merged with the annotations of before in one pass (BUDGET-1).
const FEW: usize = 16;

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

    /// The annotations `new`, sorted by line, one for each line, at their places: the line of each
    /// one that changed something, and the rows that it gained there.
    fn put(&mut self, new: Vec<Annotation>) -> Vec<(usize, isize)> {
        if new.len() > FEW {
            return self.merge(new);
        }
        let put = |n: Annotation| {
            let line = n.line;
            let (at, old) = match self.all.binary_search_by_key(&line, |o| o.line) {
                Ok(i) => (i, Some(self.all.remove(i))),
                Err(i) => (i, None),
            };
            let (a, gained) = Annotation::settle(old, n);
            a.into_iter().for_each(|a| self.all.insert(at, a));
            gained.map(|g| (line, g))
        };
        new.into_iter().filter_map(put).collect()
    }

    /// `put` of many annotations: one pass over the annotations of before.
    fn merge(&mut self, new: Vec<Annotation>) -> Vec<(usize, isize)> {
        let mut old = mem::take(&mut self.all).into_iter().peekable();
        let mut changed = Vec::new();
        for n in new {
            let line = n.line;
            self.all
                .extend(iter::from_fn(|| old.next_if(|o| o.line < line)));
            let (a, gained) = Annotation::settle(old.next_if(|o| o.line == line), n);
            self.all.extend(a);
            changed.extend(gained.map(|g| (line, g)));
        }
        self.all.extend(old);
        changed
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
        self.blocks[blocks.clone()]
            .iter()
            .zip(self.offsets.range(blocks))
            .flat_map(|(b, (line, _, _))| {
                let above = self.notes_of(line, b.src.len());
                iter::repeat_n(true, above).chain(iter::repeat_n(false, b.height()))
            })
    }

    /// The answer of a source: its annotations take the places of their lines, the last one of a
    /// line, none after the end of the text (DOC-19, DOC-20, DOC-21). The sums of the blocks after
    /// each block whose rows changed move, and the blocks from the first to the last one that
    /// changed are the change of the rows (`Remade`). For each block whose annotations changed
    /// their size, its old first text row and the rows that it gained (DOC-21).
    pub fn annotate(&mut self, mut new: Vec<Annotation>) -> Vec<(usize, isize)> {
        new.iter_mut().for_each(|n| n.reserved = false);
        self.put(new)
    }

    /// The places `places` of the structure, a source line and its rows, are there at once, empty,
    /// where no annotation is yet; a place of no rows is none (DOC-20). As `annotate`.
    pub fn reserve(&mut self, places: &[(usize, usize)]) -> Vec<(usize, isize)> {
        self.put(
            places
                .iter()
                .filter(|(_, size)| *size > 0)
                .map(|&(line, size)| Annotation::place(line, size))
                .collect(),
        )
    }

    fn put(&mut self, mut new: Vec<Annotation>) -> Vec<(usize, isize)> {
        // The last one of a line stays: a stable sort keeps the order of a line reversed.
        new.reverse();
        new.sort_by_key(|n| n.line);
        new.dedup_by_key(|n| n.line);
        new.retain(|n| n.line < self.src.len());
        let on = isize::from(self.notes.on);
        let changed = self.notes.put(new);
        let blocks = self.by_block(
            changed
                .into_iter()
                .map(|(line, gained)| (line, gained * on)),
        );
        self.restack(&blocks)
    }

    /// The rows that the annotations of each line gained, sorted by line, summed for each block.
    fn by_block(&self, lines: impl Iterator<Item = (usize, isize)>) -> Vec<(usize, isize)> {
        let mut blocks: Vec<(usize, isize)> = Vec::new();
        for (line, gained) in lines {
            let i = self.block_of_line(line).expect("a line of the text");
            match blocks.last_mut() {
                Some((b, sum)) if *b == i => *sum += gained,
                _ => blocks.push((i, gained)),
            }
        }
        blocks
    }

    /// The annotations show, or not: write mode hides them (DOC-19).
    pub fn show_annotations(&mut self, on: bool) {
        if self.notes.on == on {
            return;
        }
        self.notes.on = on;
        let sign = if on { 1 } else { -1 };
        let blocks = self.by_block(
            self.notes
                .all
                .iter()
                .map(|n| (n.line, n.rows.len() as isize * sign)),
        );
        self.restack(&blocks);
    }

    /// The annotations of the blocks `blocks`, in order, changed, and gained these rows each: the
    /// sums after each of them move by the rows gained before (BUDGET-1), and the blocks from the
    /// first to the last of them are the change of the rows (`Remade`). The old first text row of
    /// each block that gained or lost rows, and its rows.
    fn restack(&mut self, blocks: &[(usize, isize)]) -> Vec<(usize, isize)> {
        let (Some(&(first, _)), Some(&(last, _))) = (blocks.first(), blocks.last()) else {
            return Vec::new();
        };
        // The rows of the annotations of a block before: the rows now, less the rows gained.
        let text_row = |&(i, gained): &(usize, isize)| {
            let (line, row, _) = self.offsets.get(i);
            (
                row + self
                    .notes_of(line, self.blocks[i].src.len())
                    .saturating_add_signed(-gained),
                gained,
            )
        };
        let shifts = blocks
            .iter()
            .filter(|(_, gained)| *gained != 0)
            .map(text_row)
            .collect();
        let mut sum = 0;
        for (k, &(i, gained)) in blocks.iter().enumerate() {
            sum += gained;
            let end = blocks
                .get(k + 1)
                .map_or(self.offsets.len(), |&(next, _)| next + 1);
            self.offsets.add_rows(i + 1..end, sum);
        }
        self.changed = first;
        let r = self.pass.remade;
        self.remade_now(
            Remade {
                number: r.number + 1,
                from: first,
                to: last + 1,
            },
            self.blocks.len(),
        );
        self.notes.changed = (r.number + 1, blocks.to_vec());
        shifts
    }

    /// When the last change of the blocks changed only annotations: the blocks whose annotations
    /// it changed, in order, with the rows that each gained; the other blocks keep their rows
    /// (BUDGET-1).
    pub fn noted(&self) -> Option<&[(usize, isize)]> {
        (self.notes.changed.0 == self.pass.remade.number).then_some(self.notes.changed.1.as_slice())
    }

    /// The source line of each annotation after the change `change` of the lines, whose new lines
    /// are `lines`: shifted with its line. The lines that changed are the ones of `change` but for
    /// the same lines at its ends, which an editor can name too (D28-12). In them, each annotation
    /// follows its line as `change::follow_all` finds it, also through several places and moves
    /// (D28-15, D28-16), and goes when the change took that line away (DOC-19). Only the
    /// annotations from the change on move.
    pub(super) fn shift_notes(&mut self, change: &Change, lines: &[(String, Mark)]) {
        if change.same() == change.old_end && change.same() == change.new_end {
            return;
        }
        self.edits += 1;
        if self.notes.all.is_empty() {
            return;
        }
        let narrowed = change.narrowed(&self.src, lines);
        let (same, old_end, new_end) = (narrowed.same(), narrowed.old_end, narrowed.new_end);
        let all = &mut self.notes.all;
        let inside =
            all.partition_point(|n| n.line < same)..all.partition_point(|n| n.line < old_end);
        let from = inside.start;
        let moved: Vec<Annotation> = match inside.is_empty() {
            true => Vec::new(),
            false => {
                let (old, new) = (
                    &self.src[same..old_end],
                    &lines[same - change.same()..new_end - change.same()],
                );
                let to = super::change::follow_all(old, new);
                let follow = |mut n: Annotation| {
                    n.line = same + to[n.line - same]?;
                    Some(n)
                };
                let mut moved: Vec<Annotation> = all.drain(inside).filter_map(follow).collect();
                moved.sort_by_key(|n| n.line);
                moved
            }
        };
        all[from..]
            .iter_mut()
            .for_each(|n| n.line = n.line - old_end + new_end);
        all.splice(from..from, moved);
    }

    /// The version of the text: the changes of its lines so far (DOC-24).
    pub fn edits(&self) -> u64 {
        self.edits
    }
}

#[cfg(test)]
#[path = "kept_notes_tests.rs"]
mod tests;
