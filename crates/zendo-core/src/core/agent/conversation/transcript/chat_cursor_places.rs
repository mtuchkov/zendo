//! The rows of the cursor of the transcript as places (PANES-46, PANES-51, VIEW-4): the cursor, the
//! start of the selection and the press of the mouse are numbers of rows, and a place keeps each
//! on its text when the counts of the items above it arrive, or when the transcript gets other
//! sums of the same thread.
use super::Transcript;
use crate::core::agent::conversation::transcript::laid::RowPlace;
use crate::core::agent::conversation::transcript::shown::Shown;

/// The places of the cursor, of the start of the selection and of the press, with their chars.
pub struct Places {
    row: RowPlace,
    anchor: Option<(RowPlace, usize)>,
    press: Option<(RowPlace, usize)>,
}

impl Transcript {
    /// The places of the rows of the cursor in `rows`.
    pub fn places(&self, rows: &Shown) -> Places {
        let place = |(r, c): (usize, usize)| (rows.place_of(r), c);
        Places {
            row: rows.place_of(self.row),
            anchor: self.anchor.map(place),
            press: self.press.map(place),
        }
    }

    /// The rows of `places` in the rows `rows` of now.
    pub(in crate::core::agent::conversation::transcript::chat_view) fn put(
        &mut self,
        places: Places,
        rows: &Shown,
    ) {
        let row = |(p, c)| (rows.row_of(p), c);
        (self.row, self.anchor, self.press) = (
            rows.row_of(places.row),
            places.anchor.map(row),
            places.press.map(row),
        );
    }
}
