//! The place of the read cursor in the text of the document (DOC-4): new rows of the same
//! document put the cursor and the other end of the selection back on it.
use super::reader::{Pos, Reader};
use std::path::PathBuf;

/// The place of the cursor and of the other end of the selection in the text of a document: a
/// source line and a char (DOC-4), as the rows with the key `key` show them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextPlace {
    pub doc: PathBuf,
    pub key: u64,
    pub cursor: Pos,
    pub anchor: Option<Pos>,
    /// The cursor, and the other end of the selection, are on a row of the head, which has no
    /// place in the text: they keep their rows.
    pub in_head: (bool, bool),
    /// The chars of decoration before the text where the cursor and the other end stand (a
    /// bullet, a quote bar, the indent of a wrapped item).
    pub lead: (usize, usize),
}

impl TextPlace {
    /// A place with no text of its lines and no decoration.
    pub fn at(doc: PathBuf, key: u64, cursor: Pos) -> Self {
        TextPlace {
            doc,
            key,
            cursor,
            anchor: None,
            in_head: (false, false),
            lead: (0, 0),
        }
    }
}

impl Reader {
    /// The place of the cursor in the text, as the last rows showed it (DOC-4).
    pub fn at(&self) -> Option<&TextPlace> {
        self.at.as_ref()
    }

    pub fn remember(&mut self, at: TextPlace) {
        self.at = Some(at);
    }

    /// New rows of the same text with the same places: a place on the rows of the key `from` is
    /// the place on the rows of the key `to` (DOC-21).
    pub fn rekey(&mut self, from: u64, to: u64) {
        if let Some(at) = self.at.as_mut().filter(|at| at.key == from) {
            at.key = to;
        }
    }

    /// The cursor was placed or moved: its place in the text is made again from the rows.
    pub fn forget_place(&mut self) {
        self.at = None;
    }

    /// The selection changed: the other end is at the cursor now, or there is none; an other end
    /// that stays keeps its place.
    pub fn anchor_changed(&mut self) {
        let (anchor, cursor) = (self.anchor, (self.row, self.col));
        let Some(at) = self.at.as_mut() else { return };
        match anchor {
            None => (at.anchor, at.in_head.1) = (None, false),
            Some(a) if a == cursor && at.anchor.is_none() => {
                (at.anchor, at.in_head.1) = (Some(at.cursor), at.in_head.0)
            }
            Some(_) => {}
        }
    }

    /// A new text of the document: the lines of the place go through the change (DOC-4).
    pub fn text_changed(&mut self, old: &[String], new: &[String]) {
        let Some(at) = self.at.as_mut() else { return };
        at.cursor.0 = map_line(old, new, at.cursor.0);
        at.anchor = at.anchor.map(|(line, col)| (map_line(old, new, line), col));
    }

    /// New rows of the document: the cursor and the other end of the selection where their
    /// places in the text are now (DOC-4).
    pub fn put_back(&mut self, cursor: Pos, anchor: Option<Pos>) {
        // The cursor keeps its row on the screen (FILES-54).
        let y = self.row.saturating_sub(self.scroll);
        self.scroll = cursor.0.saturating_sub(y);
        (self.row, self.col, self.want) = (cursor.0, cursor.1, cursor.1);
        self.anchor = anchor;
    }
}

/// The line `line` of `old` in `new`, through the diff of the lines: a line that stays keeps its
/// place among the lines that stay; a changed or deleted line goes to the lines that took its
/// place, at its offset in them, or to the line after them (DOC-4).
pub fn map_line(old: &[String], new: &[String], line: usize) -> usize {
    let last = new.len().saturating_sub(1);
    let diff = similar::capture_diff_slices(similar::Algorithm::Myers, old, new);
    let op = diff.iter().find(|op| op.old_range().contains(&line));
    let mapped = op.map_or(new.len(), |op| {
        let (o, n) = (op.old_range(), op.new_range());
        n.start + (line - o.start).min(n.len().saturating_sub(1))
    });
    mapped.min(last)
}

#[cfg(test)]
#[path = "reader_place_tests.rs"]
mod tests;
