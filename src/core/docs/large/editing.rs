//! The edits of the owner of a large document in write mode (A6b stage 5b, DOC-32): a key edits a
//! line that a window holds whole, or a line that an edit put in; a line that is not read yet, or
//! that is longer than its window, is not edited, and the key says why. Each edit is an `Op` of the
//! write mode, with the text of the lines that it changes: no edit copies more than those lines.
use std::ops::Range;

use super::write::{Op, Writing};
use super::{LargeCmd, Out, Saved, Scan};
use crate::text::windows::{Edits, Line, Piece};
use crate::core::shared;
use std::mem;

/// The words of a key that does not edit.
pub const LOADING: &str = "this line is still loading: it can be edited when it shows";
pub const CUT: &str = "this line is longer than zendo holds of it: it cannot be edited";
pub const CONFLICT: &str = "the file changed on the disk: the edits are not saved and cannot be saved over it; esc twice drops them";
pub const SAVING: &str = "the file is being saved: the line can be edited when the save ends";
pub const NOT_YET: &str = "the file is still loading: write mode starts when its lines show";

/// What the save of the draft did, as the write mode takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Told {
    /// The file holds these bytes.
    Written(super::Written),
    /// The file changed: nothing is written.
    Changed,
    /// A backup waits for the choice of the user: nothing is written (WRITE-26).
    Waits,
    /// The save failed: nothing is written, and one more try may write (WRITE-7).
    Failed,
}

/// What a key does in write mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    Type(char),
    Newline,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    Undo,
    Redo,
}

impl super::Large {
    /// The write mode of the document, while it has one.
    pub fn writing(&self) -> Option<&Writing> {
        self.writing.as_ref()
    }

    /// The scan of the windows that show.
    fn scan_now(&self) -> Option<Scan> {
        let scanned = self.ready()?;
        Some(Scan { index: scanned.windows.index().clone(), sums: scanned.sums.clone(), stamp: scanned.stamp })
    }

    /// Write mode starts, over the edits that are not saved yet, else over the scan of the file.
    pub(super) fn start_write(&mut self) -> Result<(), &'static str> {
        if let Some(writing) = self.writing.as_mut() {
            writing.on = true;
            return Ok(());
        }
        let scan = self.scan_now().ok_or(NOT_YET)?;
        self.writing = Some(Writing::new(&scan));
        Ok(())
    }

    /// The edits go, and the draft starts over the file as the last scan saw it.
    pub(super) fn drop_edits(&mut self) {
        if let (Some(scan), Some(writing)) = (self.scan_now(), self.writing.as_mut()) {
            writing.drop_edits(&scan);
        }
    }

    /// The text of `line` of the edited document, when it can be edited.
    fn held(&self, line: usize) -> Result<String, &'static str> {
        let (Some(scanned), Some(writing)) = (self.kept(), self.writing.as_ref()) else { return Err(NOT_YET) };
        match (writing.over, writing.conflict()) {
            (false, true) => return Err(CONFLICT),
            (false, false) => return Err(SAVING),
            _ => {}
        }
        match writing.draft.edits().line(&scanned.windows, line) {
            Line::Held(text) => Ok(text.into_owned()),
            Line::Cut(_) => Err(CUT),
            Line::NotRead | Line::Past => Err(LOADING),
        }
    }

    /// `edit` with the cursor on the line `row`: the line and the char of the cursor after it.
    pub(super) fn edit(&mut self, row: usize, edit: Edit) -> Result<(usize, usize), &'static str> {
        let lines = self.lines().unwrap_or(0);
        let col = self.writing.as_ref().ok_or(NOT_YET)?.col;
        let len = |owner: &Self, line| owner.held(line).map(|text| text.chars().count());
        match edit {
            Edit::Undo | Edit::Redo => return self.history(edit),
            Edit::Left if col == 0 && row > 0 => return Ok((row - 1, len(self, row - 1).unwrap_or(0))),
            Edit::Right if len(self, row).is_ok_and(|len| col >= len) && row + 1 < lines => return Ok((row + 1, 0)),
            Edit::Home => return Ok((row, 0)),
            Edit::Left => return Ok((row, col.min(len(self, row).unwrap_or(col)).saturating_sub(1))),
            Edit::Right => return Ok((row, (col + 1).min(len(self, row).unwrap_or(col)))),
            Edit::End => return Ok((row, len(self, row).unwrap_or(col))),
            _ => {}
        }
        let text = self.held(row)?;
        let col = col.min(text.chars().count());
        let at = text.char_indices().nth(col).map_or(text.len(), |(at, _)| at);
        let (op, cursor) = match edit {
            Edit::Type(c) => (Op { at: row, removed: vec![text.clone()], added: vec![format!("{}{c}{}", &text[..at], &text[at..])] }, (row, col + 1)),
            Edit::Newline => (Op { at: row, removed: vec![text.clone()], added: vec![text[..at].to_string(), text[at..].to_string()] }, (row + 1, 0)),
            Edit::Backspace if col > 0 => {
                let before = text[..at].char_indices().last().map_or(0, |(at, _)| at);
                (Op { at: row, removed: vec![text.clone()], added: vec![format!("{}{}", &text[..before], &text[at..])] }, (row, col - 1))
            }
            Edit::Backspace if row > 0 => {
                let prev = self.held(row - 1)?;
                let cursor = (row - 1, prev.chars().count());
                (Op { at: row - 1, removed: vec![prev.clone(), text.clone()], added: vec![prev + &text] }, cursor)
            }
            Edit::Delete if at < text.len() => {
                let after = text[at..].chars().next().map_or(at, |c| at + c.len_utf8());
                (Op { at: row, removed: vec![text.clone()], added: vec![format!("{}{}", &text[..at], &text[after..])] }, (row, col))
            }
            Edit::Delete if row + 1 < lines => {
                let next = self.held(row + 1)?;
                (Op { at: row, removed: vec![text.clone(), next.clone()], added: vec![text + &next] }, (row, col))
            }
            _ => return Ok((row, col)),
        };
        let writing = self.writing.as_mut().ok_or(NOT_YET)?;
        writing.apply(op).then_some(cursor).ok_or(LOADING)
    }

    /// Undo or redo: the cursor goes to the start of the line where the op is.
    fn history(&mut self, edit: Edit) -> Result<(usize, usize), &'static str> {
        let writing = self.writing.as_mut().ok_or(NOT_YET)?;
        if !writing.over {
            return Err(if writing.conflict() { CONFLICT } else { SAVING });
        }
        let at = if edit == Edit::Undo { writing.undo() } else { writing.redo() };
        Ok((at.unwrap_or(0), 0))
    }

    /// The save of the edits, off the loop, unless one runs, none is there, or they are a conflict.
    pub(super) fn save(&mut self) -> Vec<Out> {
        let (doc, path) = (self.doc, self.path.clone());
        let Some((ticket, draft)) = self.writing.as_mut().and_then(Writing::start_save) else { return Vec::new() };
        vec![Out::Do(LargeCmd::Save { doc, ticket, path, draft })]
    }

    /// The answer of a save; `view`: the lines of the document that the view shows. A save that
    /// wrote the file, or that met a change of it, scans the file again: the draft starts over the
    /// file that it wrote, keeping the lines of the view until they are read; or the view shows
    /// the file on the disk, and the edits are a conflict (A6W-102).
    pub(super) fn saved(&mut self, ticket: shared::Ticket, answer: &Result<Saved, String>, view: Range<usize>) -> Vec<Out> {
        // A backup that waits goes to the parent, which gives it to the question (COMP-3, WRITE-26).
        let backup = match answer {
            Ok(Saved::Waits(waiting)) => Some(Out::Backup(waiting.clone())),
            _ => None,
        };
        backup.into_iter().chain(self.saved_scan(ticket, answer, view)).collect()
    }

    fn saved_scan(&mut self, ticket: shared::Ticket, answer: &Result<Saved, String>, view: Range<usize>) -> Vec<Out> {
        let told = match answer {
            Ok(Saved::Written(written)) => Told::Written(written.clone()),
            Ok(Saved::Changed) => Told::Changed,
            Ok(Saved::Waits(_)) => Told::Waits,
            Err(_) => Told::Failed,
        };
        let changed = told == Told::Changed;
        let snapshot: Vec<String> = self.rows(view.clone()).into_iter().map_while(|row| match row {
            super::Row::Text(text) | super::Row::Cut(text) => Some(text.into_owned()),
            _ => None,
        }).collect();
        let Some(writing) = self.writing.as_mut() else { return Vec::new() };
        if !writing.saved(ticket, told, (view.start, snapshot)) && !changed {
            return Vec::new();
        }
        self.scan()
    }

    /// Why the edits are in no file, when they are: they cannot be saved over the file on the
    /// disk, the scan after their save failed, or their last save did not write (WRITE-34,
    /// A6W-180, A6W-190).
    pub fn in_no_file(&self) -> Option<&'static str> {
        let writing = self.writing.as_ref()?;
        if writing.waits_for_scan() && !self.scanning() && writing.lost_on_close() {
            return Some("zendo could not read the saved file again");
        }
        let edited = !writing.saving() && writing.draft().edits().edited();
        match (edited, writing.conflict(), writing.refused) {
            (true, true, _) => Some("the file changed on the disk"),
            (true, false, Some(_)) => Some("their last save did not write"),
            _ => None,
        }
    }

    /// The last save failed, and one more try may write the edits (WRITE-7, A6W-202).
    pub fn retries(&self) -> bool {
        self.writing.as_ref().is_some_and(|writing| writing.refused == Some(true) && !writing.saving() && !writing.conflict() && writing.draft().edits().edited())
    }

    /// After a scan ended: a save that was asked while one ran goes now.
    pub(super) fn save_due(&mut self) -> Vec<Out> {
        let due = self.writing.as_mut().is_some_and(|writing| mem::take(&mut writing.due));
        if due { self.save() } else { Vec::new() }
    }

    /// The lines of the file that the lines `view` of the document show, for the reads of the
    /// view: the document itself without write mode, or when its edits are not over the windows.
    pub(super) fn file_view(&self, view: Range<usize>) -> Range<usize> {
        match self.writing.as_ref().filter(|writing| writing.over) {
            Some(writing) => file_span(writing.draft.edits(), view),
            None => view,
        }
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
    first.map_or_else(|| before..(before + 1).min(edits.file_lines()), |first| first..last)
}

#[cfg(test)]
#[path = "editing_tests.rs"]
mod tests;
