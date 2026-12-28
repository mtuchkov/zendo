//! The selection of the read view: the rows and the text that it holds, and the stops of the
//! cursor at the edges of the cells of a table (PANES-34, PANES-42). The rows come from a column or
//! from a list; a table is looked for in the rows within its reach only (BUDGET-1). The text joins
//! the rows that the wrap broke as the source holds them (PANES-70).
use super::super::{Conts, Flags, Texts};
use super::{Pos, Reader};
use crate::text::boxtable::{self, Range};
use crate::text::rejoin::{self, Cont, Part};
use crate::text::select;
use crate::text::softstop::Dir;
use std::borrow::Cow;
use std::time::Instant;

/// The rows that a table at the row `a` can hold, within its reach above and below it, with one
/// more row above them, and the first of them (PANES-35): a row above the first one is above the
/// table too, and a row after the last one is below it.
fn near<T: Texts + ?Sized>(text: &T, a: usize) -> (usize, Cow<'_, [String]>) {
    let lo = a.saturating_sub(boxtable::REACH + 1);
    (lo, text.texts(lo..a + boxtable::REACH + 1))
}

/// The position `(r, c)` in the rows of `near` from the row `lo`: a row above them is their first
/// row, which is above the table.
fn rel(lo: usize, (r, c): Pos) -> Pos {
    (r.saturating_sub(lo), c)
}

impl Reader {
    /// The selection, when it starts in a cell of a table with box borders (PANES-34).
    pub fn table<T: Texts + ?Sized>(&self, text: &T) -> Option<Range> {
        self.table_near(text).map(|(lo, _, t)| t.shifted(lo))
    }

    /// The columns of the table of the selection, when it starts in a cell of a table with box
    /// borders (PANES-34).
    pub fn table_cols<T: Texts + ?Sized>(&self, text: &T) -> Option<Option<(usize, usize)>> {
        self.table(text).map(|t| t.cols)
    }

    /// The table of the selection in the rows near it, the first of them, and the selection in
    /// them.
    fn table_near<'a, T: Texts + ?Sized>(
        &self,
        text: &'a T,
    ) -> Option<(usize, Cow<'a, [String]>, Range)> {
        let (anchor, cursor) = (self.anchor?, self.cursor());
        let (lo, rows) = near(text, anchor.0);
        let t = boxtable::in_table(&rows, rel(lo, anchor), rel(lo, cursor))?;
        Some((lo, rows, t))
    }

    /// A selection in a table: the cursor stops at the edge of its cell, and two quick presses go
    /// on to the next cell (PANES-42). `before` is the cursor before the key `act`.
    pub fn soft_stop<T: Texts + ?Sized>(&mut self, text: &T, act: &str, before: Pos, now: Instant) {
        let (Some(dir), Some(anchor)) = (Dir::of(act), self.anchor) else {
            return;
        };
        // The rows that a table at the other end holds, from the first of them, which stays while
        // the other end stays. A cursor that no stop holds keeps the place of the key.
        let (lo, rows) = near(text, anchor.0);
        let target = rel(lo, self.cursor());
        let (row, col) = self
            .stop
            .step(&rows, rel(lo, anchor), rel(lo, before), target, dir, now);
        if (row, col) != target {
            (self.row, self.col) = (row + lo, col);
        }
        if dir.horizontal() {
            self.want = self.col;
        }
    }

    /// The selected rows; without a selection, the paragraph under the cursor, which a blank row
    /// or a row of an annotation (`note`, DOC-19) ends.
    pub fn selection_rows<T: Texts + ?Sized, F: Flags + ?Sized>(
        &self,
        text: &T,
        note: &F,
    ) -> (usize, usize) {
        if let Some(((a, _), (b, _))) = self.selection() {
            return (a, b);
        }
        let blank = |i: usize| {
            note.flag(i) == Some(true) || text.text(i).is_none_or(|l| l.trim().is_empty())
        };
        let (mut a, mut b) = (self.row, self.row);
        while a > 0 && !blank(a - 1) {
            a -= 1;
        }
        while b + 1 < text.count() && !blank(b + 1) {
            b += 1;
        }
        (a, b)
    }

    /// The text of the selection; without a selection, of the paragraph under the cursor; no text
    /// of an annotation (`note`). The rows that the wrap broke join as `cont` tells (PANES-70).
    pub fn selection_text<T: Texts + ?Sized, F: Flags + ?Sized, C: Conts + ?Sized>(
        &self,
        text: &T,
        note: &F,
        cont: &C,
    ) -> String {
        if let (Some(lines), Some(anchor)) = (self.drag, self.anchor) {
            return places_text((text, note, cont), anchor, self.cursor(), lines);
        }
        if let Some((_, rows, t)) = self.table_near(text) {
            return t.text(&rows).trim().to_string();
        }
        let ends = self.selection().unwrap_or_else(|| {
            let (a, b) = self.selection_rows(text, note);
            ((a, 0), (b, usize::MAX - 1))
        });
        rows_text(text, note, |r| cont.cont(r), ends)
            .trim()
            .to_string()
    }
}

/// The text of a selection from `anchor` to `head`, both ends in it, that a drag of the mouse
/// made, from its places of `drag_places` as `places_text` gives it.
pub fn drag_text<T: Texts + ?Sized, F: Flags + ?Sized, C: Conts + ?Sized>(
    (text, note, cont): (&T, &F, &C),
    anchor: Pos,
    head: Pos,
    lines: bool,
) -> String {
    let (anchor, head) = drag_places((text, note), anchor, head, lines);
    places_text((text, note, cont), anchor, head, lines)
}

/// The text between the places `anchor` and `head` of a drag of the mouse, both ends in it: in a
/// table with box borders, of the cells of its columns, unless the drag selects whole lines
/// (`lines`, PANES-34, PANES-43); else as `rows_text`, with no common left margin of the lines
/// after the first and no spaces at the end, as a drag elsewhere copies them. The release and a key
/// right after the drag take this text (NOTE-18).
pub fn places_text<T: Texts + ?Sized, F: Flags + ?Sized, C: Conts + ?Sized>(
    (text, note, cont): (&T, &F, &C),
    anchor: Pos,
    head: Pos,
    lines: bool,
) -> String {
    let (lo, rows) = near(text, anchor.0);
    match boxtable::in_table(&rows, rel(lo, anchor), rel(lo, head)).filter(|_| !lines) {
        Some(t) => t.text(&rows).trim().to_string(),
        None => {
            let ends = (anchor.min(head), anchor.max(head));
            let text = rows_text(text, note, |r| cont.cont(r), ends);
            select::without_margin(&text.lines().collect::<Vec<_>>())
        }
    }
}

/// The places of a drag of the mouse from `anchor` to `head`, in the order of the drag: a start
/// right of the text of its row starts on the next row, and an end on the row of an annotation
/// goes into the drag, to the text next to it (DOC-19). In a table with box borders, unless the
/// drag selects whole lines (`lines`), the start stays, an end above or below the table stops at
/// the table, in the column of the start, and one left or right of it at its first or last column:
/// the cells of the columns between them are its text (PANES-34, PANES-41). The release of the
/// drag and a key right after it take their text from these places (PANES-70, NOTE-18).
pub fn drag_places<T: Texts + ?Sized, F: Flags + ?Sized>(
    (text, note): (&T, &F),
    anchor: Pos,
    head: Pos,
    lines: bool,
) -> (Pos, Pos) {
    let len = |r: usize| text.text(r).map_or(0, |row| row.trim_end().chars().count());
    let (lo, rows) = near(text, anchor.0);
    if let Some(t) = boxtable::in_table(&rows, rel(lo, anchor), rel(lo, head)).filter(|_| !lines) {
        let (r, c) = if anchor <= head { t.end } else { t.start };
        let at = text.text(lo + r).and_then(|row| select::char_at(row, c));
        return (anchor, (lo + r, at.unwrap_or_else(|| len(lo + r))));
    }
    let flagged = |r: usize| note.flag(r) == Some(true);
    let (start, end) = (anchor.min(head), anchor.max(head));
    let past = text
        .text(start.0)
        .is_some_and(|row| start.1 >= row.trim_end().chars().count());
    let start = if past && start.0 < end.0 {
        (start.0 + 1, 0)
    } else {
        start
    };
    let start = (start.0..=end.0)
        .find(|&r| !flagged(r))
        .filter(|_| flagged(start.0))
        .map_or(start, |r| (r, 0));
    let end = (start.0..end.0)
        .rev()
        .find(|&r| !flagged(r))
        .filter(|_| flagged(end.0))
        .map_or(end, |r| (r, len(r)));
    if anchor <= head {
        (start, end)
    } else {
        (end, start)
    }
}

/// The text of the rows from `(r1, c1)` to `(r2, c2)`, both chars in it, with no row of an
/// annotation (`note`, DOC-19): a row that the wrap continued joins the row above it as `cont`
/// tells, and each other row starts a line (PANES-70). An end past the last row is the end of the
/// last row.
pub fn rows_text<T: Texts + ?Sized, F: Flags + ?Sized>(
    text: &T,
    note: &F,
    cont: impl Fn(usize) -> Option<Cont>,
    ((r1, c1), (r2, c2)): (Pos, Pos),
) -> String {
    let last = text.count().saturating_sub(1);
    let (r2, c2) = if r2 > last {
        (last, usize::MAX - 1)
    } else {
        (r2, c2)
    };
    let rows = text.texts(r1..r2 + 1);
    let parts: Vec<Part> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| (r1 + i, row))
        .filter(|(r, _)| note.flag(*r) != Some(true))
        .map(|(r, row)| Part {
            text: row,
            cont: cont(r),
            from: if r == r1 { c1 } else { 0 },
            to: if r == r2 { c2 + 1 } else { usize::MAX },
        })
        .collect();
    rejoin::joined(&parts)
}
