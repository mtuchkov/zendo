//! The place of the read cursor in the text of the document (DOC-4): new rows of the same
//! document put the cursor and the other end of the selection back on it.
use super::reader::{Pos, Reader};

/// The place of the cursor and of the other end of the selection in the text of a document: a
/// source line and a char (DOC-4), as the rows with the key `key` show them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextPlace {
    pub doc: std::path::PathBuf,
    pub key: u64,
    pub cursor: Pos,
    pub anchor: Option<Pos>,
    /// The cursor, and the other end of the selection, are on a row of the head, which has no
    /// place in the text: they keep their rows.
    pub in_head: (bool, bool),
    /// The text of the lines of the cursor and of the other end: a new text finds them again
    /// near their old line numbers; none when it is not known.
    pub lines: (Option<String>, Option<String>),
    /// The chars of decoration before the text where the cursor stands (a bullet, a quote bar).
    pub lead: usize,
}

impl TextPlace {
    /// A place with no text of its lines and no decoration.
    pub fn at(doc: std::path::PathBuf, key: u64, cursor: Pos) -> Self {
        TextPlace { doc, key, cursor, anchor: None, in_head: (false, false), lines: (None, None), lead: 0 }
    }
}

/// The line of `text` nearest to `at` in `lines`, where the line `at` is no longer `text`.
pub fn find_line(lines: &[&str], at: usize, text: Option<&str>) -> usize {
    let last = lines.len().saturating_sub(1);
    let Some(text) = text.filter(|text| lines.get(at) != Some(text)) else { return at.min(last) };
    let near = (1..=lines.len()).flat_map(|d| [at.checked_sub(d), Some(at + d)]).flatten();
    near.into_iter().find(|i| lines.get(*i) == Some(&text)).unwrap_or(at.min(last))
}

impl Reader {
    /// The place of the cursor in the text, as the last rows showed it (DOC-4).
    pub fn at(&self) -> Option<&TextPlace> {
        self.at.as_ref()
    }

    pub fn remember(&mut self, at: TextPlace) {
        self.at = Some(at);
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
            Some(a) if a == cursor && at.anchor.is_none() => (at.anchor, at.in_head.1) = (Some(at.cursor), at.in_head.0),
            Some(_) => {}
        }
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
