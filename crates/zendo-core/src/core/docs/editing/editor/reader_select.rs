//! The selection of the read view: the rows and the text that it holds, and the stops of the
//! cursor at the edges of the cells of a table (PANES-34, PANES-42). The rows come from a column or
//! from a list; a table is looked for in the rows within its reach only (BUDGET-1). The text joins
//! the rows that the wrap broke as the source holds them (PANES-70).
use super::super::{Conts, Flags, Texts};
use super::{Pos, Reader};
use crate::text::boxtable::{self, Range};
use crate::text::rejoin::{self, Part};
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

    /// The first row of the selection, and the selected text of each row.
    pub fn selected_rows<T: Texts + ?Sized>(&self, text: &T) -> Option<(usize, Vec<String>)> {
        let ((r1, c1), (r2, c2)) = self.selection()?;
        let part = |(i, line): (usize, &String)| {
            let r = r1 + i;
            let chars: Vec<char> = line.trim_end().chars().collect();
            let from = if r == r1 { c1.min(chars.len()) } else { 0 };
            let to = if r == r2 {
                (c2 + 1).min(chars.len())
            } else {
                chars.len()
            };
            chars[from..to.max(from)].iter().collect::<String>()
        };
        let lines = text.texts(r1..r2.min(text.count().saturating_sub(1)) + 1);
        Some((r1, lines.iter().enumerate().map(part).collect()))
    }

    /// Each selected row that is no row of an annotation (`note`), with its selected text: an
    /// annotation is no text (DOC-19).
    pub fn selected_text<T: Texts + ?Sized, F: Flags + ?Sized>(
        &self,
        text: &T,
        note: &F,
    ) -> Option<Vec<(usize, String)>> {
        let (r1, parts) = self.selected_rows(text)?;
        Some(
            parts
                .into_iter()
                .enumerate()
                .map(|(i, p)| (r1 + i, p))
                .filter(|(r, _)| note.flag(*r) != Some(true))
                .collect(),
        )
    }

    /// The text of the selection; without a selection, of the paragraph under the cursor; no text
    /// of an annotation (`note`). The rows that the wrap broke join as `cont` tells (PANES-70).
    pub fn selection_text<T: Texts + ?Sized, F: Flags + ?Sized, C: Conts + ?Sized>(
        &self,
        text: &T,
        note: &F,
        cont: &C,
    ) -> String {
        if let Some((_, rows, t)) = self.table_near(text) {
            return t.text(&rows).trim().to_string();
        }
        let ends = self.selection().unwrap_or_else(|| {
            let (a, b) = self.selection_rows(text, note);
            ((a, 0), (b, usize::MAX - 1))
        });
        rows_text(text, note, cont, ends)
    }
}

/// The text of a selection from `anchor` to `head`, both ends in it, that a drag of the mouse
/// made: in a table with box borders, of the cells of its columns, unless the drag selects whole
/// lines (`lines`, PANES-34, PANES-43); else as `rows_text`, with no common left margin of the
/// lines after the first, as a drag elsewhere copies them.
pub fn drag_text<T: Texts + ?Sized, F: Flags + ?Sized, C: Conts + ?Sized>(
    (text, note, cont): (&T, &F, &C),
    anchor: Pos,
    head: Pos,
    lines: bool,
) -> String {
    let (lo, rows) = near(text, anchor.0);
    match boxtable::in_table(&rows, rel(lo, anchor), rel(lo, head)).filter(|_| !lines) {
        Some(t) => t.text(&rows).trim().to_string(),
        None => {
            let text = rows_text(text, note, cont, (anchor.min(head), anchor.max(head)));
            select::without_margin(&text.lines().collect::<Vec<_>>())
        }
    }
}

/// The text of the rows from `(r1, c1)` to `(r2, c2)`, both chars in it, with no row of an
/// annotation (`note`, DOC-19): a row that the wrap continued joins the row above it as `cont`
/// tells, and each other row starts a line (PANES-70).
pub fn rows_text<T: Texts + ?Sized, F: Flags + ?Sized, C: Conts + ?Sized>(
    text: &T,
    note: &F,
    cont: &C,
    ((r1, c1), (r2, c2)): (Pos, Pos),
) -> String {
    let r2 = r2.min(text.count().saturating_sub(1));
    let rows = text.texts(r1..r2 + 1);
    let parts: Vec<Part> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| (r1 + i, row))
        .filter(|(r, _)| note.flag(*r) != Some(true))
        .map(|(r, row)| Part {
            text: row,
            cont: cont.cont(r),
            from: if r == r1 { c1 } else { 0 },
            to: if r == r2 { c2 + 1 } else { usize::MAX },
        })
        .collect();
    rejoin::joined(&parts).trim().to_string()
}
