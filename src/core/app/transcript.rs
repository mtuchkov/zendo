//! The chat transcript as text to read: `tab` from the chat input moves the keys here. The cursor
//! and the selection keys of read mode work on the rows of the thread; `y` copies, and `a` adds
//! the text to the chat input as a chip of its own color.
use super::shown::{Local, Shown};
use std::time::Instant;

pub use crate::core::shared::CHAT_MARK;

/// The cursor in the transcript, over the rows of the last frame.
#[derive(Clone, Default)]
pub struct Transcript {
    /// The transcript has the keys of the chat pane, not the input.
    on: bool,
    /// The rows of the last frame, shared with the view: the cursor reads the rows that it needs.
    rows: Shown,
    row: usize,
    col: usize,
    want: usize,
    anchor: Option<(usize, usize)>,
    /// Where the mouse went down: a drag starts the selection there (PANES-50).
    press: Option<(usize, usize)>,
    /// Ctrl or Shift in the drag: whole lines, also in a table (PANES-43).
    free: bool,
    /// The stop of the selection keys at the edge of a cell of a table (PANES-42).
    stop: crate::text::softstop::SoftStop,
}

/// A selection in a table with box borders: the rows of its item, and the range in them.
pub struct Table {
    local: Local,
    range: crate::text::boxtable::Range,
}

impl Transcript {
    /// The transcript has the keys of the chat pane.
    pub fn on(&self) -> bool {
        self.on
    }

    /// The keys go to the transcript, with the cursor at its end, or back to the input.
    pub fn focus(&mut self, on: bool) {
        self.on = on;
        if on {
            self.to_end();
        }
    }

    pub fn rows(&self) -> &Shown {
        &self.rows
    }

    /// The text of row `r`; empty past the last row.
    pub fn row_text(&self, r: usize) -> String {
        self.rows.text(r).unwrap_or_default()
    }

    /// The row and the char of the cursor.
    pub fn cursor(&self) -> (usize, usize) {
        (self.row, self.col)
    }

    pub fn place(&mut self, row: usize, col: usize) {
        (self.row, self.col, self.want) = (row, col, col);
    }

    /// A click: the keys go to the transcript, with the cursor at `row` and `col` (PANES-46).
    pub fn enter_at(&mut self, row: usize, col: usize) {
        self.on = true;
        self.anchor = None;
        (self.press, self.free) = (Some((row, col)), false);
        self.place(row, col);
    }

    /// A drag of the mouse: the selection goes from the press to `row` and `col` (PANES-50).
    pub fn drag_to(&mut self, row: usize, col: usize) {
        if self.anchor.is_none() {
            self.anchor = self.press;
        }
        self.place(row, col);
    }

    /// Ctrl or Shift in the drag: the selection takes whole lines, also in a table (PANES-43).
    pub fn set_free(&mut self, free: bool) {
        self.free = free;
    }

    pub fn unselect(&mut self) {
        self.anchor = None;
    }

    /// A key that moves the cursor, changes the selection or leaves the transcript. False: the
    /// action is not one of the transcript alone.
    pub fn key(&mut self, act: &str, page: isize, now: Instant) -> bool {
        if act.starts_with("select_") && self.anchor.is_none() {
            self.anchor = Some((self.row, self.col));
        }
        let before = (self.row, self.col);
        match act {
            "down" | "select_down" => self.move_rows(1),
            "up" | "select_up" => self.move_rows(-1),
            "left" | "select_left" => self.move_col(-1),
            "right" | "select_right" => self.move_col(1),
            "select_word_left" => self.move_word(false),
            "select_word_right" => self.move_word(true),
            "page_down" => self.move_rows(page),
            "page_up" => self.move_rows(-page),
            "top" => self.move_rows(-(isize::MAX / 4)),
            "bottom" => self.move_rows(isize::MAX / 4),
            "select" => self.anchor = if self.anchor.is_some() { None } else { Some((self.row, self.col)) },
            "back" if self.anchor.is_some() => self.anchor = None,
            "back" | "input" => self.on = false,
            _ => return false,
        }
        self.soft_stop(act, before, now);
        true
    }

    fn len(&self, r: usize) -> usize {
        self.rows.text(r).map_or(0, |l| l.trim_end().chars().count())
    }

    /// The draw: the rows of the thread, with their shell blocks and steps. When they end above
    /// the cursor (another thread, a shorter transcript), the cursor goes to the last row, and a
    /// selection that started below them ends.
    pub fn show_rows(&mut self, rows: Shown) {
        self.rows = rows;
        if self.anchor.is_some_and(|(r, _)| r >= self.rows.len()) {
            self.anchor = None;
        }
        if self.row >= self.rows.len() {
            self.row = self.rows.len().saturating_sub(1);
            self.col = self.col.min(self.len(self.row).saturating_sub(1));
        }
    }

    /// The items with a row in `rows` get the counts of their render (`Shown::settle`); the cursor
    /// and the selection stay on their text. True when a row moved.
    pub fn settle(&mut self, rows: std::ops::Range<usize>) -> bool {
        let place = |(r, c): (usize, usize)| (self.rows.place_of(r), c);
        let held = (place((self.row, 0)).0, self.anchor.map(place), self.press.map(place));
        if !self.rows.settle(rows) {
            return false;
        }
        let row = |(p, c)| (self.rows.row_of(p), c);
        (self.row, self.anchor, self.press) = (self.rows.row_of(held.0), held.1.map(row), held.2.map(row));
        true
    }

    /// The rows of the selection get the counts of their render before a read of all of them.
    pub fn settle_selection(&mut self) {
        while let Some(((a, _), (b, _))) = self.selection()
            && self.settle(a..b + 1)
        {}
    }

    /// The rows go until the next draw gives new ones; the cursor and the selection stay.
    pub fn release_rows(&mut self) {
        self.rows = Shown::default();
    }

    /// A selection is under way.
    pub fn selecting(&self) -> bool {
        self.anchor.is_some()
    }

    /// The item and the step at `row`, when a step is there; none for a whole run (INTER-2).
    pub fn step_at(&self, row: usize) -> Option<(usize, Option<usize>)> {
        self.rows.step_at(row)
    }

    /// The cursor on the last row with text, without a selection.
    pub fn to_end(&mut self) {
        self.to_last_text();
        (self.anchor, self.press, self.free) = (None, None, false);
    }

    /// The cursor on the last row with text; a selection keeps its start (PANES-54).
    pub fn to_last_text(&mut self) {
        self.row = self.rows.last_text();
        self.col = 0;
        self.want = 0;
    }

    pub fn move_rows(&mut self, by: isize) {
        let last = self.rows.len().saturating_sub(1) as isize;
        self.row = (self.row as isize + by).clamp(0, last.max(0)) as usize;
        self.col = self.want.min(self.len(self.row).saturating_sub(1));
    }

    /// By chars, across rows.
    pub fn move_col(&mut self, by: isize) {
        let len = self.len(self.row);
        match by < 0 {
            true if self.col > 0 => self.col = self.col.min(len).saturating_sub(1),
            true if self.row > 0 => {
                self.row -= 1;
                self.col = self.len(self.row).saturating_sub(1);
            }
            false if self.col + 1 < len => self.col += 1,
            false if self.row + 1 < self.rows.len() => (self.row, self.col) = (self.row + 1, 0),
            _ => {}
        }
        self.want = self.col;
    }

    fn space(&self) -> bool {
        self.rows.text(self.row).and_then(|r| r.chars().nth(self.col)).is_none_or(char::is_whitespace)
    }

    /// To the start of the next word, or of this or the previous word.
    pub fn move_word(&mut self, right: bool) {
        let step = |t: &mut Self| {
            let before = (t.row, t.col);
            t.move_col(if right { 1 } else { -1 });
            (t.row, t.col) != before
        };
        if right {
            while !self.space() && step(self) {}
            while self.space() && step(self) {}
            return;
        }
        while step(self) && self.space() {}
        while self.col > 0 && !self.row_text(self.row).chars().nth(self.col - 1).is_none_or(char::is_whitespace) {
            self.move_col(-1);
        }
    }

    /// The command of the shell block under the cursor.
    pub fn block(&self) -> Option<String> {
        self.rows.block_at(self.row)
    }

    /// The selection, start before end, both ends in it.
    pub fn selection(&self) -> Option<((usize, usize), (usize, usize))> {
        let a = self.anchor?;
        let c = (self.row, self.col);
        Some(if a <= c { (a, c) } else { (c, a) })
    }

    /// The selection, when it starts in a cell of a table with box borders (PANES-34): a table is
    /// in the rows of one item.
    pub fn table(&self) -> Option<Table> {
        let anchor = self.anchor.filter(|_| !self.free)?;
        let local = self.rows.around(anchor.0);
        let range = crate::text::boxtable::in_table(&local.rows, local.inside(anchor), local.inside((self.row, self.col)))?;
        Some(Table { local, range })
    }

    /// A selection in a table: the cursor stops at the edge of its cell, and two quick presses go
    /// on to the next cell (PANES-42).
    pub fn soft_stop(&mut self, act: &str, before: (usize, usize), now: Instant) {
        let (Some(dir), Some(anchor)) = (crate::text::softstop::Dir::of(act), self.anchor) else { return };
        let local = self.rows.around(anchor.0);
        let target = local.inside((self.row, self.col));
        let to = self.stop.step(&local.rows, local.inside(anchor), local.inside(before), target, dir, now);
        if to != target {
            (self.row, self.col) = local.outside(to);
        }
        if dir.horizontal() {
            self.want = self.col;
        }
    }

    /// The selected chars of row `i`, end exclusive; `table` is the selection in a table.
    pub fn marked(&self, table: Option<&Table>, i: usize) -> Option<(usize, usize)> {
        if let Some(t) = table {
            return t.range.chars(&t.local.rows, t.local.inside((i, 0)).0);
        }
        let ((r1, c1), (r2, c2)) = self.selection().filter(|((r1, _), (r2, _))| (*r1..=*r2).contains(&i))?;
        let n = self.len(i);
        Some((if i == r1 { c1 } else { 0 }, if i == r2 { c2 + 1 } else { n.max(1) }))
    }

    /// The selected text; without a selection, the message under the cursor (the rows between
    /// blank rows).
    pub fn text(&self) -> String {
        if let Some(t) = self.table() {
            return t.range.text(&t.local.rows).trim().to_string();
        }
        let ((r1, c1), (r2, c2)) = self.selection().unwrap_or_else(|| {
            let blank = |i: usize| self.rows.text(i).is_none_or(|l| l.trim().is_empty());
            let a = (0..=self.row).rev().take_while(|i| !blank(*i)).last().unwrap_or(self.row);
            let b = (self.row..self.rows.len()).take_while(|i| !blank(*i)).last().unwrap_or(self.row);
            ((a, 0), (b, usize::MAX - 1))
        });
        let rows = (r1..=r2.min(self.rows.len().saturating_sub(1))).map(|r| {
            let chars: Vec<char> = self.row_text(r).trim_end().chars().collect();
            let from = if r == r1 { c1.min(chars.len()) } else { 0 };
            let to = if r == r2 { (c2 + 1).min(chars.len()) } else { chars.len() };
            chars[from..to.max(from)].iter().collect::<String>()
        });
        rows.map(|r| r.trim_start_matches(" › ").to_string()).collect::<Vec<_>>().join("\n").trim().to_string()
    }
}

#[cfg(test)]
#[path = "transcript_tests.rs"]
mod tests;
