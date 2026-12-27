//! What the screen draws of the read view of a large document, as plain data (VIEW-1, DOC-34): the
//! rows from the top of the view, the line of the cursor, the words of a failure and the caret of
//! write mode. A line can be far longer than the screen is wide, so each row copies only the part
//! that the screen can show, and the line of the cursor in write mode the text round the caret.
use std::ops::Range;

use super::{LargeDocs, Row, Writing};
use crate::core::shared::large_draw::Draw;

/// The chars that the view copies for each column of the screen. A char fills one column or more,
/// but for a mark that fills none: four for each column leave room for three such marks, and more
/// than three marks for each column cut the row short. The screen cuts each row to its width by the
/// width of each char (`ui::read_large`).
const CHARS_PER_COLUMN: usize = 4;

impl LargeDocs {
    /// What the screen draws of the view in `height` lines `width` columns wide: the rows from its
    /// top, the line of its cursor, the words of the last failure of its owner, and the caret of
    /// write mode with the text round it; no rows while no view shows. A view always has its
    /// owner: `view` opens them together and `hide` closes them together, and only the unit tests
    /// send `Msg::Close` for the document of the view.
    pub fn draw(&self, height: usize, width: usize) -> Draw {
        let Some((view, owner)) = self
            .view
            .as_ref()
            .and_then(|view| Some((view, self.owners.get(&view.doc())?)))
        else {
            return Draw::default();
        };
        let span = width.saturating_mul(CHARS_PER_COLUMN);
        let rows = owner.rows_cut(view.top()..view.top() + height, |text| chars(text, 0..span));
        let col = owner
            .writing()
            .filter(|writing| writing.on())
            .map(Writing::col);
        let line = view.row()..view.row() + 1;
        let around = col.and_then(|col| owner.rows_cut(line, |text| round(text, col, span)).pop());
        let (caret, around) = match (col, around) {
            // The caret in the text round it: `round` starts at most `span` chars before it, and
            // a caret past the end of the line is at the end of the line.
            (Some(col), Some(Row::Text(around))) => {
                (Some(col.min(span).min(around.chars().count())), around)
            }
            (col, _) => (col, String::new()),
        };
        Draw {
            cursor: view
                .row()
                .checked_sub(view.top())
                .filter(|at| *at < rows.len()),
            rows,
            failed: owner.failed().unwrap_or_default().to_string(),
            caret,
            around,
        }
    }
}

/// The chars `chars` of `text`, cut on the boundaries of chars; the work is in the end of the
/// range, not in the length of the text.
fn chars(text: &str, chars: Range<usize>) -> String {
    let start = text
        .char_indices()
        .nth(chars.start)
        .map_or(text.len(), |(at, _)| at);
    let rest = &text[start..];
    let end = rest
        .char_indices()
        .nth(chars.len())
        .map_or(rest.len(), |(at, _)| at);
    rest[..end].to_string()
}

/// The chars of `text` round the caret at the char `col`: `span` chars before it, as far as the
/// line goes, and `span` chars from it; a caret past the end of the line is at its end.
fn round(text: &str, col: usize, span: usize) -> String {
    let at = col.min(text.chars().count());
    chars(text, at - at.min(span)..at + span + 1)
}
