//! The reader of the note: the read cursor, the selection, and the scroll (ADR 0008). The reader does
//! not see the app: its methods take the rows of the document that the model keeps (DOC-2).
pub use super::reader_place::TextPlace;
use super::{Flags, Texts};
use crate::core::shared::JUMP_LEAD;
use crate::text::softstop::SoftStop;

pub use crate::core::shared::read_place::Pos;

#[derive(Default)]
pub struct Reader {
    /// The first row on the screen; write mode scrolls with it too.
    pub(super) scroll: usize,
    pub(super) row: usize,
    pub(super) col: usize,
    /// The column that the cursor wants on up and down.
    pub(super) want: usize,
    /// The other end of the selection.
    pub(super) anchor: Option<Pos>,
    /// The stop at the edge of a table cell (PANES-42).
    stop: SoftStop,
    /// The screen row of the cursor at the last draw: a mode change keeps it.
    cursor_y: usize,
    /// After a mode change: the screen row that the cursor keeps at the next draw.
    keep_y: Option<usize>,
    /// The place of the cursor in the text: new rows of the same document put it back (DOC-4).
    pub(super) at: Option<TextPlace>,
    /// A press of the mouse or a place that comes back holds the view: it follows the cursor with
    /// no margin until the cursor leaves the rows of the margin. So the text under the pointer
    /// does not move (PANES-73), a tab shows the rows that it showed (TABS-8), and no move of the
    /// cursor or the wheel moves the view the other way.
    held: bool,
}

/// The rows that the view keeps between the cursor and its top or its bottom.
const MARGIN: usize = 3;

fn len_of<T: Texts + ?Sized>(text: &T, row: usize) -> usize {
    text.text(row).map_or(0, |l| l.trim_end().chars().count())
}

impl Reader {
    pub fn row(&self) -> usize {
        self.row
    }

    pub fn col(&self) -> usize {
        self.col
    }

    pub fn cursor(&self) -> Pos {
        (self.row, self.col)
    }

    pub fn anchor(&self) -> Option<Pos> {
        self.anchor
    }

    pub fn scroll(&self) -> usize {
        self.scroll
    }

    pub fn cursor_y(&self) -> usize {
        self.cursor_y
    }

    /// The cursor on a char; up and down keep its column.
    pub fn place(&mut self, row: usize, col: usize) {
        (self.row, self.col, self.want, self.held) = (row, col, col, false);
    }

    /// A press of the mouse puts the cursor on row `row`, char `col`, and holds the view
    /// (PANES-73).
    pub fn press(&mut self, row: usize, col: usize) {
        self.place(row, col);
        self.held = true;
    }

    /// The cursor on a row, `JUMP_LEAD` rows under the top of the view.
    pub fn jump(&mut self, row: usize) {
        (self.row, self.held) = (row, false);
        self.scroll = row.saturating_sub(JUMP_LEAD);
    }

    /// Back in a document: the view and the cursor where the user left them, without a selection;
    /// the view holds its rows (TABS-8).
    pub fn set_place(&mut self, scroll: usize, row: usize, col: usize) {
        (self.scroll, self.row, self.col, self.want, self.anchor) = (scroll, row, col, col, None);
        self.held = true;
    }

    /// Another document: the first row, without a selection. The column stays.
    pub fn go_top(&mut self) {
        (self.scroll, self.row, self.anchor, self.held) = (0, 0, None, false);
    }

    /// Another document: the first char, without a selection.
    pub fn go_start(&mut self) {
        self.go_top();
        self.col = 0;
    }

    /// Start a selection at the cursor, when there is none.
    pub fn select(&mut self) {
        self.anchor.get_or_insert((self.row, self.col));
    }

    pub fn unselect(&mut self) {
        self.anchor = None;
    }

    pub fn toggle_select(&mut self) {
        self.anchor = if self.anchor.is_some() {
            None
        } else {
            Some((self.row, self.col))
        };
    }

    /// Move the cursor by rows; the column stays where it can.
    pub fn move_rows<T: Texts + ?Sized>(&mut self, text: &T, by: isize) {
        let last = text.count().saturating_sub(1) as isize;
        self.row = (self.row as isize + by).clamp(0, last.max(0)) as usize;
        self.col = self.want.min(len_of(text, self.row).saturating_sub(1));
    }

    /// The cursor goes over the rows of annotations `note` and never into them (DOC-22): from such
    /// a row it goes on to the next row of text in the direction of its move, else back.
    pub fn off_notes<T: Texts + ?Sized, F: Flags + ?Sized>(
        &mut self,
        text: &T,
        note: &F,
        down: bool,
    ) {
        if note.flag(self.row) != Some(true) {
            return;
        }
        let below = (self.row..)
            .map_while(|r| note.flag(r).map(|f| (r, f)))
            .find(|(_, f)| !f)
            .map(|(r, _)| r);
        let above = (0..self.row).rev().find(|&r| note.flag(r) == Some(false));
        if let Some(row) = if down {
            below.or(above)
        } else {
            above.or(below)
        } {
            self.row = row;
            self.col = self.want.min(len_of(text, row).saturating_sub(1));
        }
    }

    /// Move the cursor by one char, across rows.
    pub fn move_col<T: Texts + ?Sized>(&mut self, text: &T, right: bool) {
        let len = len_of(text, self.row);
        if !right {
            if self.col > 0 {
                self.col = self.col.min(len).saturating_sub(1);
            } else if self.row > 0 {
                self.row -= 1;
                self.col = len_of(text, self.row).saturating_sub(1);
            }
        } else if self.col + 1 < len {
            self.col += 1;
        } else if self.row + 1 < text.count() {
            self.row += 1;
            self.col = 0;
        }
        self.want = self.col;
    }

    /// The char `back` chars before the cursor is a space, or there is none.
    fn space<T: Texts + ?Sized>(&self, text: &T, back: usize) -> bool {
        text.text(self.row)
            .and_then(|r| r.chars().nth(self.col - back))
            .is_none_or(char::is_whitespace)
    }

    /// One char to the side; true when the cursor moved.
    fn step<T: Texts + ?Sized>(&mut self, text: &T, right: bool, steps: &mut u32) -> bool {
        let before = self.cursor();
        self.move_col(text, right);
        *steps += 1;
        self.cursor() != before
    }

    /// The cursor to the start of the next word, or of this or the previous word. The result is
    /// the count of the moves by one char.
    pub fn move_word<T: Texts + ?Sized>(&mut self, text: &T, right: bool) -> u32 {
        let mut n = 0;
        if right {
            // Over the rest of this word, then over the spaces.
            while !self.space(text, 0) && self.step(text, true, &mut n) {}
            while self.space(text, 0) && self.step(text, true, &mut n) {}
            return n;
        }
        // Over the spaces before, then to the first char of the word.
        while self.step(text, false, &mut n) && self.space(text, 0) {}
        while self.col > 0 && !self.space(text, 1) {
            self.move_col(text, false);
            n += 1;
        }
        n
    }

    /// The wheel: the view and the cursor move by `n` rows.
    pub fn wheel(&mut self, up: bool, n: usize) {
        self.scroll = if up {
            self.scroll.saturating_sub(n)
        } else {
            self.scroll + n
        };
        self.row = if up {
            self.row.saturating_sub(n)
        } else {
            self.row + n
        };
    }

    /// The selection, start before end, both ends in it.
    pub fn selection(&self) -> Option<(Pos, Pos)> {
        let a = self.anchor?;
        let c = self.cursor();
        Some(if a <= c { (a, c) } else { (c, a) })
    }

    /// New rows of the same text above the view: the view starts at the row `scroll`, and the
    /// cursor and the other end of the selection go to the rows `row` and `anchor`, with their
    /// columns (DOC-25, D22-1, D22-2).
    pub fn rows_moved(&mut self, scroll: usize, row: usize, anchor: Option<usize>) {
        (self.scroll, self.row) = (scroll, row);
        if let (Some(a), Some(to)) = (self.anchor.as_mut(), anchor) {
            a.0 = to;
        }
    }

    /// A mode change: the cursor keeps its row on the screen at the next draw.
    pub fn keep_screen_row(&mut self) {
        self.keep_y = Some(self.cursor_y);
    }

    /// The draw of read mode: the cursor stays in the text, and the view of `h` rows follows it.
    pub fn fit<T: Texts + ?Sized>(&mut self, text: &T, h: usize) {
        self.row = self.row.min(text.count().saturating_sub(1));
        let total = text.count();
        // A held view follows with no margin (PANES-73, TABS-8); the hold ends when the cursor
        // leaves the rows of the margin, also at the ends of the document.
        let margin = if self.held { 0 } else { MARGIN };
        self.follow_by(self.row, h, total, margin);
        self.held &= in_margin(self.row, self.scroll, h);
        self.col = self.col.min(len_of(text, self.row).saturating_sub(1));
    }

    /// The view of `h` rows follows the cursor row `vrow` of `total` rows, with a margin.
    pub fn follow(&mut self, vrow: usize, h: usize, total: usize) {
        self.follow_by(vrow, h, total, MARGIN);
    }

    /// The view of `h` rows follows the cursor row `vrow` of `total` rows, with a margin of at
    /// most `margin` rows.
    fn follow_by(&mut self, vrow: usize, h: usize, total: usize, margin: usize) {
        if let Some(y) = self.keep_y.take() {
            self.scroll = vrow.saturating_sub(y);
        }
        self.scroll = scrolled(self.scroll, vrow, (h, total), margin);
        self.cursor_y = vrow.saturating_sub(self.scroll);
    }
}

/// The row `vrow` is in the rows of the margin of a view of `h` rows from the row `scroll`.
fn in_margin(vrow: usize, scroll: usize, h: usize) -> bool {
    let margin = MARGIN.min(h / 4);
    vrow < scroll + margin || vrow + margin >= scroll + h
}

/// The first row of a view of `h` of `total` rows, from the first row `scroll`, that shows row
/// `vrow` with a margin of at most `margin` rows.
fn scrolled(scroll: usize, vrow: usize, (h, total): (usize, usize), margin: usize) -> usize {
    let margin = margin.min(h / 4);
    // A broken state can give any scroll: past the rows it is the end of them (FAIL-1).
    let scroll = scroll.min(total);
    let scroll = if vrow < scroll + margin {
        vrow.saturating_sub(margin)
    } else if vrow + margin >= scroll + h {
        vrow + margin + 1 - h
    } else {
        scroll
    };
    scroll.min(total.saturating_sub(h))
}

#[path = "reader_select.rs"]
mod select;
pub(super) use select::{drag_text, rows_text};

#[cfg(test)]
#[path = "reader_tests.rs"]
mod tests;
