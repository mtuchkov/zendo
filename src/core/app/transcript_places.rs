//! The rows of the cursor of the transcript as places (PANES-46, PANES-51, VIEW-4): the cursor, the
//! start of the selection and the press of the mouse are numbers of rows, and a place keeps each
//! on its text when the counts of the items above it arrive, or when the transcript gets other
//! sums of the same thread.
use super::Transcript;
use crate::core::app::{RowPlace, Shown};

/// The places of the cursor, of the start of the selection and of the press, with their chars.
pub struct Places {
    row: RowPlace,
    anchor: Option<(RowPlace, usize)>,
    press: Option<(RowPlace, usize)>,
}

impl Transcript {
    /// The places of the rows that the transcript holds, in its rows.
    pub fn places(&self) -> Places {
        let place = |(r, c): (usize, usize)| (self.rows.place_of(r), c);
        Places { row: self.rows.place_of(self.row), anchor: self.anchor.map(place), press: self.press.map(place) }
    }

    /// The rows of `places` in the rows of now.
    pub(in crate::core::app::chat_view) fn put(&mut self, places: Places) {
        let row = |(p, c)| (self.rows.row_of(p), c);
        (self.row, self.anchor, self.press) = (self.rows.row_of(places.row), places.anchor.map(row), places.press.map(row));
    }

    /// `rows` are the rows of the same thread with other sums: the cursor and the selection stay
    /// on their text (PANES-54, PANES-56).
    pub(in crate::core::app::chat_view) fn show_same(&mut self, rows: Shown) {
        let places = self.places();
        self.show_rows(rows);
        self.put(places);
    }

    /// The items with a row in `rows` get the counts of their render (`Shown::settle`); the cursor
    /// and the selection stay on their text. True when a row moved.
    pub(in crate::core::app::chat_view) fn settle(&mut self, rows: std::ops::Range<usize>) -> bool {
        let places = self.places();
        let moved = self.rows.settle(rows);
        if moved {
            self.put(places);
        }
        moved
    }

    /// The rows of the selection get the counts of their render before a read of all of them.
    pub(in crate::core::app::chat_view) fn settle_selection(&mut self) {
        while let Some(((a, _), (b, _))) = self.selection()
            && self.settle(a..b + 1)
        {}
    }
}
