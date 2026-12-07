//! The geometry of a change of read mode (DOC-2, DOC-7, BUDGET-1): the rows of the blocks that the
//! change did not touch are taken from the geometry of before, moved when no reader holds it; only
//! the rows of the blocks between are put together again. The blocks before the first block that
//! changed are the ones of before (`Remade`), and so are the blocks from `Remade::to`; the blocks
//! between whose rows are the rows of before are found from `to` back, and stop at the first block
//! that differs: the work follows the blocks that the change touched, not the length (BUDGET-1).
use super::Geometry;
use crate::text::markdown::{Kept, Remade};
use std::ops::Range;
use std::rc::Rc;

/// The geometry of the blocks `kept` under the head rows `head`, with the key `key`, after the
/// geometry `base` of before. `before` is the key of the rows of before when the change rendered a
/// window of the same text: the rows above the first one that changed are the same (DOC-25).
pub(super) fn geometry(base: Option<Rc<Geometry>>, kept: &Kept, head: &[String], key: u64, before: Option<u64>) -> Geometry {
    let remade = kept.remade();
    let first = head.len();
    // The rows of before are of the blocks of the update before, under the same head.
    let base = base.filter(|b| b.blocks == Some(remade.number.wrapping_sub(1)) && b.head == first && b.text.get(..first) == Some(head));
    let (text, rows, code, note) = match (base, kept.noted()) {
        (Some(base), Some(blocks)) => noted(base, kept, first, blocks),
        (Some(base), None) => patched(base, kept, first, remade),
        (None, _) => whole(kept, head),
    };
    let kept_rows = before.map(|k| (k, first + kept.changed()));
    Geometry { key, text, rows, head: first, code, note, kept: kept_rows, blocks: Some(remade.number) }
}

/// The rows, the row of each source line, and whether each row is code and an annotation.
type Rows = (Vec<String>, Vec<usize>, Vec<bool>, Vec<bool>);

/// The rows of each block under `head`.
fn whole(kept: &Kept, head: &[String]) -> Rows {
    let (first, all) = (head.len(), 0..kept.block_count());
    let text = head.iter().chain(kept.text_rows()).cloned().collect();
    let rows = kept.rows_in(all.clone()).map(|r| r + first).collect();
    let code = std::iter::repeat_n(false, first).chain(kept.code_rows_in(all.clone())).collect();
    let note = std::iter::repeat_n(false, first).chain(kept.note_rows_in(all)).collect();
    (text, rows, code, note)
}

/// The rows of `base` with the rows of the blocks of `kept` that the change `remade` touched put in
/// again, up to the blocks at the end whose rows are the rows at the end of `base`: those stay, and
/// the row of each of their source lines moves by the rows that the blocks before them gained or
/// lost.
fn patched(base: Rc<Geometry>, kept: &Kept, first: usize, remade: Remade) -> Rows {
    let mut g = Rc::try_unwrap(base).unwrap_or_else(|b| (*b).clone());
    let from = remade.from;
    let (line0, row0) = kept.start_of(from);
    let to = same_end(&g, kept, first, from..remade.to);
    let (line1, row1) = kept.start_of(to);
    let (tail_rows, tail_lines) = (kept.totals().0 - row1, kept.line_count() - line1);
    let (old_rows, old_lines) = (g.text.len() - tail_rows, g.rows.len() - tail_lines);
    let (old, now) = (old_rows, first + row1);
    g.text.splice(first + row0..old_rows, kept.text_rows_in(from..to).cloned());
    g.code.splice(first + row0..old_rows, kept.code_rows_in(from..to));
    g.note.splice(first + row0..old_rows, kept.note_rows_in(from..to));
    g.rows.splice(line0..old_lines, kept.rows_in(from..to).map(|r| r + first));
    let lines = g.rows.len();
    if old != now {
        g.rows[lines - tail_lines..].iter_mut().for_each(|r| *r = *r - old + now);
    }
    (g.text, g.rows, g.code, g.note)
}

/// The rows of `base` after a change of the annotations of the blocks `blocks` of `kept`, with the
/// rows that each gained: the rows of those blocks are put in again, the other rows move over, and
/// the row of each other source line moves by the rows gained above it (DOC-19, BUDGET-1).
fn noted(base: Rc<Geometry>, kept: &Kept, first: usize, blocks: &[(usize, isize)]) -> Rows {
    let g = Rc::try_unwrap(base).unwrap_or_else(|b| (*b).clone());
    let n = blocks.len();
    let (mut text, mut code, mut note) = (Column::of(g.text, n), Column::of(g.code, n), Column::of(g.note, n));
    let (mut rows, mut moved, mut gained) = (g.rows, (0, 0), 0isize);
    for &(i, by) in blocks {
        let ((line, row), (end_line, end_row)) = (kept.start_of(i), kept.start_of(i + 1));
        // The rows of before of the block: its rows now, less the rows gained above it and in it.
        let start = (first + row).saturating_add_signed(-gained);
        let len = (end_row - row).saturating_add_signed(-by);
        let (block_text, block_code, block_note, block_rows) = kept.block_rows(i);
        text.replace(start - moved.0, len, block_text.cloned());
        code.replace(start - moved.0, len, block_code);
        note.replace(start - moved.0, len, block_note);
        rows[moved.1..line].iter_mut().for_each(|r| *r = r.saturating_add_signed(gained));
        rows[line..end_line].iter_mut().zip(block_rows).for_each(|(slot, r)| *slot = first + r);
        (moved, gained) = ((start + len, end_line), gained + by);
    }
    rows[moved.1..].iter_mut().for_each(|r| *r = r.saturating_add_signed(gained));
    (text.done(), rows, code.done(), note.done())
}

/// A count of changed blocks up to which their rows are put in place, each with a move of the
/// rows after it; the rows of more blocks move once into new rows (BUDGET-1).
const FEW: usize = 16;

/// A column of the rows of before, changed in place, or moved into the rows now with no copy.
enum Column<T> {
    InPlace { rows: Vec<T>, at: usize },
    Moved { old: std::vec::IntoIter<T>, new: Vec<T> },
}

impl<T> Column<T> {
    /// The column `old` for a change of `blocks` blocks.
    fn of(old: Vec<T>, blocks: usize) -> Self {
        match blocks {
            0..=FEW => Column::InPlace { rows: old, at: 0 },
            _ => Column::Moved { new: Vec::with_capacity(old.len()), old: old.into_iter() },
        }
    }

    /// The next `keep` rows of before stay, the `len` rows after them go, and `put` come.
    fn replace(&mut self, keep: usize, len: usize, put: impl Iterator<Item = T>) {
        match self {
            Column::InPlace { rows, at } => {
                let (from, before) = (*at + keep, rows.len());
                rows.splice(from..from + len, put);
                *at = (from + len + rows.len()) - before;
            }
            Column::Moved { old, new } => {
                new.extend(old.by_ref().take(keep));
                old.by_ref().take(len).for_each(drop);
                new.extend(put);
            }
        }
    }

    /// The rows now, with the rest of the rows of before.
    fn done(self) -> Vec<T> {
        match self {
            Column::InPlace { rows, .. } => rows,
            Column::Moved { old, mut new } => {
                new.extend(old);
                new
            }
        }
    }
}

/// The first block of `kept` from which each block has the rows, the code rows and the rows of its
/// source lines that the end of `g` has, in the blocks `touched`: the blocks from it stay. The
/// blocks after `touched` are the blocks at the end of before (`Remade::to`), with no compare.
fn same_end(g: &Geometry, kept: &Kept, first: usize, touched: Range<usize>) -> usize {
    let (rows, lines) = (kept.totals().0, kept.line_count());
    // The rows of before past the prefix that the change kept: the end can take no more.
    let (line0, row0) = kept.start_of(touched.start);
    let (room_rows, room_lines) = ((g.text.len() - first).saturating_sub(row0), g.rows.len().saturating_sub(line0));
    let differs = |&i: &usize| {
        let (line, row) = kept.start_of(i);
        let tail = (rows - row, lines - line);
        tail.0 > room_rows || tail.1 > room_lines || !block_same(g, kept, i, tail)
    };
    touched.clone().rev().find(differs).map_or(touched.start, |i| i + 1)
}

/// Whether the block `i` of `kept`, the last `tail_rows` rows and `tail_lines` source lines from
/// its start, has the rows of `g` at the same distance from its end.
fn block_same(g: &Geometry, kept: &Kept, i: usize, (tail_rows, tail_lines): (usize, usize)) -> bool {
    let block = i..i + 1;
    let (line, row) = kept.start_of(i);
    let (end_line, end_row) = kept.start_of(i + 1);
    let at = g.text.len() - tail_rows;
    let rows: Range<usize> = at..at + (end_row - row);
    let line_at = g.rows.len() - tail_lines;
    let text = kept.text_rows_in(block.clone()).eq(g.text[rows.clone()].iter());
    let code = kept.code_rows_in(block.clone()).eq(g.code[rows.clone()].iter().copied());
    let note = kept.note_rows_in(block.clone()).eq(g.note[rows].iter().copied());
    // The rows of its lines, from its first row.
    let old = g.rows[line_at..line_at + (end_line - line)].iter().map(|r| r.wrapping_sub(at));
    text && code && note && kept.rows_in(block).map(|r| r - row).eq(old)
}

#[cfg(test)]
#[path = "geometry_make_tests.rs"]
mod tests;
