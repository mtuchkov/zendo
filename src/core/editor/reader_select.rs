//! The selection of the read view: the rows and the text that it holds, and the stops of the
//! cursor at the edges of the cells of a table (PANES-34, PANES-42). The rows come from a column or
//! from a list; a table is looked for in the rows within its reach only (BUDGET-1).
use super::super::{Flags, Texts};
use super::{Pos, Reader};
use crate::text::boxtable::{self, Range};
use crate::text::softstop::Dir;
use std::borrow::Cow;
use std::time::Instant;

/// The rows from the row `a` less the reach of a table to the row `b` and the reach after it, and
/// the first of them: the rows that a table at `a` can hold (PANES-35).
fn near<T: Texts + ?Sized>(text: &T, a: usize, b: usize) -> (usize, Cow<'_, [String]>) {
    let lo = a.saturating_sub(boxtable::REACH);
    (lo, text.texts(lo..a.max(b) + boxtable::REACH + 1))
}

impl Reader {
    /// The selection, when it starts in a cell of a table with box borders (PANES-34).
    pub fn table<T: Texts + ?Sized>(&self, text: &T) -> Option<Range> {
        self.table_near(text).map(|(lo, _, t)| t.shifted(lo))
    }

    /// The table of the selection in the rows near it, the first of them, and the selection in
    /// them.
    fn table_near<'a, T: Texts + ?Sized>(&self, text: &'a T) -> Option<(usize, Cow<'a, [String]>, Range)> {
        let (anchor, cursor) = (self.anchor?, self.cursor());
        let (lo, rows) = near(text, anchor.0, cursor.0);
        let t = boxtable::in_table(&rows, (anchor.0 - lo, anchor.1), (cursor.0 - lo, cursor.1))?;
        Some((lo, rows, t))
    }

    /// A selection in a table: the cursor stops at the edge of its cell, and two quick presses go
    /// on to the next cell (PANES-42). `before` is the cursor before the key `act`.
    pub fn soft_stop<T: Texts + ?Sized>(&mut self, text: &T, act: &str, before: Pos, now: Instant) {
        let (Some(dir), Some(anchor)) = (Dir::of(act), self.anchor) else { return };
        // The rows that a table at the other end holds, from the first of them, which stays while
        // the other end stays.
        let (lo, rows) = near(text, anchor.0, before.0.max(self.row));
        let rel = |(r, c): Pos| (r.saturating_sub(lo), c);
        let (row, col) = self.stop.step(&rows, rel(anchor), rel(before), rel(self.cursor()), dir, now);
        (self.row, self.col) = (row + lo, col);
        if dir.horizontal() {
            self.want = self.col;
        }
    }

    /// The selected rows; without a selection, the paragraph under the cursor, which a blank row
    /// or a row of an annotation (`note`, DOC-19) ends.
    pub fn selection_rows<T: Texts + ?Sized, F: Flags + ?Sized>(&self, text: &T, note: &F) -> (usize, usize) {
        if let Some(((a, _), (b, _))) = self.selection() {
            return (a, b);
        }
        let blank = |i: usize| note.flag(i) == Some(true) || text.text(i).is_none_or(|l| l.trim().is_empty());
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
            let to = if r == r2 { (c2 + 1).min(chars.len()) } else { chars.len() };
            chars[from..to.max(from)].iter().collect::<String>()
        };
        let lines = text.texts(r1..r2.min(text.count().saturating_sub(1)) + 1);
        Some((r1, lines.iter().enumerate().map(part).collect()))
    }

    /// Each selected row that is no row of an annotation (`note`), with its selected text: an
    /// annotation is no text (DOC-19).
    pub fn selected_text<T: Texts + ?Sized, F: Flags + ?Sized>(&self, text: &T, note: &F) -> Option<Vec<(usize, String)>> {
        let (r1, parts) = self.selected_rows(text)?;
        Some(parts.into_iter().enumerate().map(|(i, p)| (r1 + i, p)).filter(|(r, _)| note.flag(*r) != Some(true)).collect())
    }

    /// The text of the selection; without a selection, of the paragraph under the cursor; no text
    /// of an annotation (`note`).
    pub fn selection_text<T: Texts + ?Sized, F: Flags + ?Sized>(&self, text: &T, note: &F) -> String {
        if let Some((_, rows, t)) = self.table_near(text) {
            return t.text(&rows).trim().to_string();
        }
        if let Some(parts) = self.selected_text(text, note) {
            return parts.into_iter().map(|(_, p)| p).collect::<Vec<_>>().join("\n").trim().to_string();
        }
        let last = text.count().saturating_sub(1);
        let (a, b) = self.selection_rows(text, note);
        let rows = text.texts(a..b.min(last) + 1);
        let rows: Vec<&str> = rows.iter().map(|s| s.trim_end()).collect();
        rows.join("\n").trim().to_string()
    }
}
