//! The chat transcript as text to read: `tab` from the chat input moves the keys here. The cursor
//! and the selection keys of read mode work on the rows of the thread, which the model of the
//! thread holds and each read gets (MODEL-7); `y` copies, and `a` adds the text to the chat input
//! as a chip of its own color.
use crate::core::agent::conversation::transcript::lay;
use crate::core::agent::conversation::transcript::shown::{Local, Shown};
use std::time::Instant;

use crate::text::boxtable;
use crate::text::boxtable::Range;
use crate::text::rejoin::{self, Cont, Part};
use crate::text::softstop::{Dir, SoftStop};

/// The cursor in the transcript, over the rows of the last fit.
#[derive(Clone, Default)]
pub struct Transcript {
    /// The transcript has the keys of the chat pane, not the input.
    on: bool,
    row: usize,
    col: usize,
    want: usize,
    anchor: Option<(usize, usize)>,
    /// Where the mouse went down: a drag starts the selection there (PANES-50).
    press: Option<(usize, usize)>,
    /// Ctrl or Shift in the drag: whole lines, also in a table (PANES-43).
    free: bool,
    /// The stop of the selection keys at the edge of a cell of a table (PANES-42).
    stop: SoftStop,
}

/// A selection in a table with box borders: the rows of its item, and the range in them.
pub struct Table {
    local: Local,
    range: Range,
}

impl Transcript {
    /// The transcript has the keys of the chat pane.
    pub fn on(&self) -> bool {
        self.on
    }

    /// The keys go to the transcript, with the cursor at its end, or back to the input.
    pub(super) fn focus(&mut self, on: bool, rows: &Shown) {
        self.on = on;
        if on {
            self.go_to_end(rows);
        }
    }

    /// The text of row `r` of `rows`; empty past the last row.
    pub fn row_text(&self, r: usize, rows: &Shown) -> String {
        rows.text(r).unwrap_or_default()
    }

    /// The row and the char of the cursor.
    pub fn cursor(&self) -> (usize, usize) {
        (self.row, self.col)
    }

    pub(super) fn place(&mut self, row: usize, col: usize) {
        (self.row, self.col, self.want) = (row, col, col);
    }

    /// A click: the keys go to the transcript, with the cursor at `row` and `col` (PANES-46).
    pub(super) fn enter_at(&mut self, row: usize, col: usize) {
        self.on = true;
        self.anchor = None;
        (self.press, self.free) = (Some((row, col)), false);
        self.place(row, col);
    }

    /// A drag of the mouse: the selection goes from the press to `row` and `col` (PANES-50).
    pub(super) fn drag_to(&mut self, row: usize, col: usize) {
        if self.anchor.is_none() {
            self.anchor = self.press;
        }
        self.place(row, col);
    }

    /// Ctrl or Shift in the drag: the selection takes whole lines, also in a table (PANES-43).
    pub(super) fn set_free(&mut self, free: bool) {
        self.free = free;
    }

    pub(super) fn unselect(&mut self) {
        self.anchor = None;
    }

    /// A key that moves the cursor, changes the selection or leaves the transcript. False: the
    /// action is not one of the transcript alone.
    pub(super) fn key(&mut self, act: &str, page: isize, now: Instant, rows: &Shown) -> bool {
        if act.starts_with("select_") && self.anchor.is_none() {
            self.anchor = Some((self.row, self.col));
        }
        let before = (self.row, self.col);
        match act {
            "down" | "select_down" => self.move_rows(1, rows),
            "up" | "select_up" => self.move_rows(-1, rows),
            "left" | "select_left" => self.move_col(-1, rows),
            "right" | "select_right" => self.move_col(1, rows),
            "select_word_left" => self.move_word(false, rows),
            "select_word_right" => self.move_word(true, rows),
            "page_down" => self.move_rows(page, rows),
            "page_up" => self.move_rows(-page, rows),
            "top" => self.move_rows(-(isize::MAX / 4), rows),
            "bottom" => self.move_rows(isize::MAX / 4, rows),
            "select" => {
                self.anchor = if self.anchor.is_some() {
                    None
                } else {
                    Some((self.row, self.col))
                }
            }
            "back" if self.anchor.is_some() => self.anchor = None,
            "back" | "input" => self.on = false,
            _ => return false,
        }
        self.soft_stop(act, before, now, rows);
        true
    }

    fn len(r: usize, rows: &Shown) -> usize {
        rows.text(r).map_or(0, |l| l.trim_end().chars().count())
    }

    /// The fit: the rows of the thread. When they end above the cursor (another thread, a shorter
    /// transcript), the cursor goes to the last row, and a selection that started below them
    /// ends.
    pub(super) fn show_rows(&mut self, rows: &Shown) {
        if self.anchor.is_some_and(|(r, _)| r >= rows.len()) {
            self.anchor = None;
        }
        if self.row >= rows.len() {
            self.row = rows.len().saturating_sub(1);
            self.col = self.col.min(Self::len(self.row, rows).saturating_sub(1));
        }
    }

    /// A selection is under way.
    pub fn selecting(&self) -> bool {
        self.anchor.is_some()
    }

    /// The item and the step at `row` of `rows`, when a step is there; none for a whole run
    /// (INTER-2).
    pub fn step_at(&self, row: usize, rows: &Shown) -> Option<(usize, Option<usize>)> {
        rows.step_at(row)
    }

    /// The cursor on the last row with text, without a selection.
    pub(super) fn go_to_end(&mut self, rows: &Shown) {
        self.go_to_last_text(rows);
        (self.anchor, self.press, self.free) = (None, None, false);
    }

    /// The cursor on the last row with text; a selection keeps its start (PANES-54).
    pub(super) fn go_to_last_text(&mut self, rows: &Shown) {
        self.row = rows.last_text();
        self.col = 0;
        self.want = 0;
    }

    pub(super) fn move_rows(&mut self, by: isize, rows: &Shown) {
        let last = rows.len().saturating_sub(1) as isize;
        self.row = (self.row as isize + by).clamp(0, last.max(0)) as usize;
        self.col = self.want.min(Self::len(self.row, rows).saturating_sub(1));
    }

    /// By chars, across rows.
    pub(super) fn move_col(&mut self, by: isize, rows: &Shown) {
        let len = Self::len(self.row, rows);
        match by < 0 {
            true if self.col > 0 => self.col = self.col.min(len).saturating_sub(1),
            true if self.row > 0 => {
                self.row -= 1;
                self.col = Self::len(self.row, rows).saturating_sub(1);
            }
            false if self.col + 1 < len => self.col += 1,
            false if self.row + 1 < rows.len() => (self.row, self.col) = (self.row + 1, 0),
            _ => {}
        }
        self.want = self.col;
    }

    fn space(&self, rows: &Shown) -> bool {
        rows.text(self.row)
            .and_then(|r| r.chars().nth(self.col))
            .is_none_or(char::is_whitespace)
    }

    /// To the start of the next word, or of this or the previous word.
    pub(super) fn move_word(&mut self, right: bool, rows: &Shown) {
        let step = |t: &mut Self| {
            let before = (t.row, t.col);
            t.move_col(if right { 1 } else { -1 }, rows);
            (t.row, t.col) != before
        };
        if right {
            while !self.space(rows) && step(self) {}
            while self.space(rows) && step(self) {}
            return;
        }
        while step(self) && self.space(rows) {}
        while self.col > 0
            && !self
                .row_text(self.row, rows)
                .chars()
                .nth(self.col - 1)
                .is_none_or(char::is_whitespace)
        {
            self.move_col(-1, rows);
        }
    }

    /// The command of the shell block under the cursor in `rows`.
    pub fn block(&self, rows: &Shown) -> Option<String> {
        rows.block_at(self.row)
    }

    /// The selection, start before end, both ends in it.
    pub fn selection(&self) -> Option<((usize, usize), (usize, usize))> {
        let a = self.anchor?;
        let c = (self.row, self.col);
        Some(if a <= c { (a, c) } else { (c, a) })
    }

    /// The selection, when it starts in a cell of a table with box borders (PANES-34): a table is
    /// in the rows of one item.
    pub fn table(&self, rows: &Shown) -> Option<Table> {
        let anchor = self.anchor.filter(|_| !self.free)?;
        let local = rows.around(anchor.0);
        let range = boxtable::in_table(
            &local.rows,
            local.inside(anchor),
            local.inside((self.row, self.col)),
        )?;
        Some(Table { local, range })
    }

    /// A selection in a table: the cursor stops at the edge of its cell, and two quick presses go
    /// on to the next cell (PANES-42).
    pub(super) fn soft_stop(
        &mut self,
        act: &str,
        before: (usize, usize),
        now: Instant,
        rows: &Shown,
    ) {
        let (Some(dir), Some(anchor)) = (Dir::of(act), self.anchor) else {
            return;
        };
        let local = rows.around(anchor.0);
        let target = local.inside((self.row, self.col));
        let to = self.stop.step(
            &local.rows,
            local.inside(anchor),
            local.inside(before),
            target,
            dir,
            now,
        );
        if to != target {
            (self.row, self.col) = local.outside(to);
        }
        if dir.horizontal() {
            self.want = self.col;
        }
    }

    /// The selected chars of row `i`, end exclusive; `table` is the selection in a table.
    pub fn marked(&self, table: Option<&Table>, i: usize, rows: &Shown) -> Option<(usize, usize)> {
        if let Some(t) = table {
            return t.range.chars(&t.local.rows, t.local.inside((i, 0)).0);
        }
        let ((r1, c1), (r2, c2)) = self
            .selection()
            .filter(|((r1, _), (r2, _))| (*r1..=*r2).contains(&i))?;
        let n = Self::len(i, rows);
        Some((
            if i == r1 { c1 } else { 0 },
            if i == r2 { c2 + 1 } else { n.max(1) },
        ))
    }

    /// The selected text; without a selection, the message under the cursor (the rows between
    /// blank rows). The rows that the wrap broke join as the source holds them (PANES-70).
    pub fn text(&self, rows: &Shown) -> String {
        if let Some(t) = self.table(rows) {
            return t.range.text(&t.local.rows).trim().to_string();
        }
        let ((r1, c1), (r2, c2)) = self.selection().unwrap_or_else(|| {
            let blank = |i: usize| rows.text(i).is_none_or(|l| l.trim().is_empty());
            let a = (0..=self.row)
                .rev()
                .take_while(|i| !blank(*i))
                .last()
                .unwrap_or(self.row);
            let b = (self.row..rows.len())
                .take_while(|i| !blank(*i))
                .last()
                .unwrap_or(self.row);
            ((a, 0), (b, usize::MAX - 1))
        });
        // A row past the last one ends the selection at the end of the last row.
        let last = r2.min(rows.len().saturating_sub(1));
        let texts: Vec<(String, Option<Cont>)> = (r1..=last)
            .map(|r| rows.text_cont(r).unwrap_or_default())
            .collect();
        let parts: Vec<Part> = texts
            .iter()
            .zip(r1..)
            .map(|((text, cont), r)| Part {
                text,
                cont: *cont,
                from: if r == r1 { c1 } else { 0 },
                to: if r == r2 { c2 + 1 } else { usize::MAX },
            })
            .collect();
        rejoin::joined(&parts)
            .lines()
            .map(|line| {
                let line = line.strip_prefix(lay::USER).unwrap_or(line);
                line.strip_prefix(lay::STEERED).unwrap_or(line)
            })
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string()
    }
}

#[path = "chat_cursor_places.rs"]
mod places;
pub use places::Places;

#[cfg(test)]
#[path = "chat_cursor_rows_tests.rs"]
mod rows_tests;
#[cfg(test)]
#[path = "chat_cursor_tests.rs"]
mod tests;
