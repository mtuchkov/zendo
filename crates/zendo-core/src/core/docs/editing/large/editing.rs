//! The edits of the owner of a large document in write mode (A6b stage 5b, DOC-32): a key edits a
//! line that a window holds whole, or a line that an edit put in; a line that is not read yet, or
//! that is longer than its window, is not edited, and the key says why. Each edit is an `Op` of the
//! write mode, with the text of the lines that it changes: no edit copies more than those lines.
use std::ops::Range;

use super::write::{Op, Writing};
use super::{Edit, Scan};
use crate::text::windows::{Edits, Line, Piece};

/// The words of a key that does not edit.
pub const LOADING: &str = "this line is still loading: it can be edited when it shows";
pub const CUT: &str = "this line is longer than zendo holds of it: it cannot be edited";
pub const CONFLICT: &str = "the file changed on the disk: the edits are not saved and cannot be saved over it; esc twice drops them";
pub const SAVING: &str = "the file is being saved: the line can be edited when the save ends";
pub const NOT_YET: &str = "the file is still loading: write mode starts when its lines show";

impl super::Large {
    /// The write mode of the document, while it has one.
    pub fn writing(&self) -> Option<&Writing> {
        self.writing.as_ref()
    }

    /// The scan of the windows that show.
    fn scan_now(&self) -> Option<Scan> {
        let scanned = self.ready()?;
        Some(Scan {
            index: scanned.windows.index().clone(),
            sums: scanned.sums.clone(),
            stamp: scanned.stamp,
        })
    }

    /// Write mode starts, over the edits that are not saved yet, else over the scan of the file.
    pub(super) fn start_write(&mut self) -> Result<(), &'static str> {
        if let Some(writing) = self.writing.as_mut() {
            writing.turn_on();
            return Ok(());
        }
        let scan = self.scan_now().ok_or(NOT_YET)?;
        self.writing = Some(Writing::new(&scan));
        Ok(())
    }

    /// Write mode of a tab that comes back starts with the cursor at the char `col`, or waits for
    /// the scan (TABS-25).
    pub(super) fn resume_write(&mut self, col: usize) {
        self.resume = self.start_write().err().map(|_| col);
        if self.resume.is_none() {
            self.writing
                .iter_mut()
                .for_each(|writing| writing.place(col));
        }
    }

    /// The edits go, and the draft starts over the file as the last scan saw it.
    pub(super) fn drop_edits(&mut self) {
        if let (Some(scan), Some(writing)) = (self.scan_now(), self.writing.as_mut()) {
            writing.drop_edits(&scan);
        }
    }

    /// The text of `line` of the edited document, when it can be edited.
    fn held(&self, line: usize) -> Result<String, &'static str> {
        let (Some(scanned), Some(writing)) = (self.kept(), self.writing.as_ref()) else {
            return Err(NOT_YET);
        };
        match (writing.over(), writing.conflict()) {
            (false, true) => return Err(CONFLICT),
            (false, false) => return Err(SAVING),
            _ => {}
        }
        match writing.draft().edits().line(&scanned.windows, line) {
            Line::Held(text) => Ok(text.into_owned()),
            Line::Cut(_) => Err(CUT),
            Line::NotRead | Line::Past => Err(LOADING),
        }
    }

    /// `edit` with the cursor on the line `row`: the line and the char of the cursor after it.
    pub(super) fn edit(&mut self, row: usize, edit: Edit) -> Result<(usize, usize), &'static str> {
        let col = self.writing.as_ref().ok_or(NOT_YET)?.col();
        match edit {
            Edit::Undo | Edit::Redo => self.history(edit),
            Edit::Left | Edit::Right | Edit::Home | Edit::End => Ok(self.moved(row, col, edit)),
            _ => self.change(row, col, edit),
        }
    }

    /// The place of the cursor after the move `edit` from the char `col` of the line `row`: left
    /// and right go over the end of a line to the next one; home is the start of the line.
    fn moved(&self, row: usize, col: usize, edit: Edit) -> (usize, usize) {
        let lines = self.lines().unwrap_or(0);
        let len = |line| self.held(line).map(|text| text.chars().count());
        match edit {
            Edit::Left if col == 0 && row > 0 => (row - 1, len(row - 1).unwrap_or(0)),
            Edit::Right if len(row).is_ok_and(|len| col >= len) && row + 1 < lines => (row + 1, 0),
            Edit::Left => (row, col.min(len(row).unwrap_or(col)).saturating_sub(1)),
            Edit::Right => (row, (col + 1).min(len(row).unwrap_or(col))),
            Edit::End => (row, len(row).unwrap_or(col)),
            _ => (row, 0),
        }
    }

    /// The change `edit` of the text at the char `col` of the line `row`, as an op of write mode:
    /// the place of the cursor after it. An edit that changes nothing keeps the cursor.
    fn change(
        &mut self,
        row: usize,
        col: usize,
        edit: Edit,
    ) -> Result<(usize, usize), &'static str> {
        let text = self.held(row)?;
        let col = col.min(text.chars().count());
        let at = text
            .char_indices()
            .nth(col)
            .map_or(text.len(), |(at, _)| at);
        let found = match in_line(&text, (row, col, at), edit) {
            Some(done) => Some(done),
            None => self.joined(text, (row, col), edit)?,
        };
        let Some((op, cursor)) = found else {
            return Ok((row, col));
        };
        let writing = self.writing.as_mut().ok_or(NOT_YET)?;
        writing.apply(op).then_some(cursor).ok_or(LOADING)
    }

    /// The op of `edit` that joins the line `text` of `row` with the line before it (a backspace at
    /// its start) or after it (a delete at its end), with the cursor after it; none when there is no
    /// such line.
    fn joined(
        &self,
        text: String,
        (row, col): (usize, usize),
        edit: Edit,
    ) -> Result<Option<Change>, &'static str> {
        let lines = self.lines().unwrap_or(0);
        Ok(match edit {
            Edit::Backspace if row > 0 => {
                let prev = self.held(row - 1)?;
                let cursor = (row - 1, prev.chars().count());
                let removed = vec![prev.clone(), text.clone()];
                Some((
                    Op {
                        at: row - 1,
                        removed,
                        added: vec![prev + &text],
                    },
                    cursor,
                ))
            }
            Edit::Delete if row + 1 < lines => {
                let next = self.held(row + 1)?;
                let removed = vec![text.clone(), next.clone()];
                Some((
                    Op {
                        at: row,
                        removed,
                        added: vec![text + &next],
                    },
                    (row, col),
                ))
            }
            _ => None,
        })
    }

    /// Undo or redo: the cursor goes to the start of the line where the op is.
    fn history(&mut self, edit: Edit) -> Result<(usize, usize), &'static str> {
        let writing = self.writing.as_mut().ok_or(NOT_YET)?;
        if !writing.over() {
            return Err(if writing.conflict() { CONFLICT } else { SAVING });
        }
        let at = if edit == Edit::Undo {
            writing.undo()
        } else {
            writing.redo()
        };
        Ok((at.unwrap_or(0), 0))
    }

    /// The lines of the file that the lines `view` of the document show, for the reads of the
    /// view: the document itself without write mode, or when its edits are not over the windows.
    pub(super) fn file_view(&self, view: Range<usize>) -> Range<usize> {
        match self.writing.as_ref().filter(|writing| writing.over()) {
            Some(writing) => file_span(writing.draft().edits(), view),
            None => view,
        }
    }
}

/// An op of write mode with the line and the char of the cursor after it.
type Change = (Op, (usize, usize));

/// The op of `edit` inside the line `text` of `row`, at its char `col` and its byte `at`, with the
/// cursor after it; none for an edit that joins two lines or does nothing inside the line.
fn in_line(text: &str, (row, col, at): (usize, usize, usize), edit: Edit) -> Option<Change> {
    let one = |added: Vec<String>| Op {
        at: row,
        removed: vec![text.to_string()],
        added,
    };
    match edit {
        Edit::Type(c) => Some((
            one(vec![format!("{}{c}{}", &text[..at], &text[at..])]),
            (row, col + 1),
        )),
        Edit::Newline => Some((
            one(vec![text[..at].to_string(), text[at..].to_string()]),
            (row + 1, 0),
        )),
        Edit::Backspace if col > 0 => {
            let before = text[..at].char_indices().last().map_or(0, |(at, _)| at);
            Some((
                one(vec![format!("{}{}", &text[..before], &text[at..])]),
                (row, col - 1),
            ))
        }
        Edit::Delete if at < text.len() => {
            let after = text[at..].chars().next().map_or(at, |c| at + c.len_utf8());
            Some((
                one(vec![format!("{}{}", &text[..at], &text[after..])]),
                (row, col),
            ))
        }
        _ => None,
    }
}

/// The lines of the file that the lines `lines` of the edited document show, from the first to
/// the last; where they show none, the line of the file after the last one before them.
pub(super) fn file_span(edits: &Edits, lines: Range<usize>) -> Range<usize> {
    let (mut start, mut first, mut last, mut before) = (0, None, 0, 0);
    for piece in edits.pieces() {
        if start >= lines.end {
            break;
        }
        let len = match piece {
            Piece::File(file) => file.len(),
            Piece::Added(added) => added.len(),
        };
        if let Piece::File(file) = piece {
            if start + len <= lines.start {
                before = file.end;
            } else {
                first.get_or_insert(file.start + lines.start.saturating_sub(start));
                last = file.start + (lines.end.min(start + len) - start);
            }
        }
        start += len;
    }
    first.map_or_else(
        || before..(before + 1).min(edits.file_lines()),
        |first| first..last,
    )
}

#[cfg(test)]
#[path = "editing_tests.rs"]
mod tests;
