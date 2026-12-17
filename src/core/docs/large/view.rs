//! The read view of the large document that the note pane shows (A6b draft, stage 3a): the line
//! at the top of the screen and the line of the cursor, over the line index of the owner. A move
//! changes these two numbers with the number of lines of the index, so that a key does no work in
//! the size of the file; the owner then reads what no window holds, off the loop.
use std::ops::Range;
use std::path::{Path, PathBuf};
use crate::core::shared::JUMP_LEAD;

/// A move of the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// The cursor `by` lines down, up when negative; the view follows it.
    Lines(isize),
    /// A turn of the wheel: the view and the cursor `n` lines.
    Wheel { up: bool, n: usize },
    /// The first line; the last line, in the view of the last lines.
    Home,
    End,
    /// The cursor on the line `row`, the view from the line `top`, else with the cursor
    /// `JUMP_LEAD` lines under its top, as a jump of the reader: the place of an open (A6W-92).
    To { top: Option<usize>, row: usize },
}

/// The view of one large document: one row of the screen for each line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    doc: u64,
    path: PathBuf,
    top: usize,
    row: usize,
    height: usize,
    /// The top and the line of a move `To` past the end of the document: the view goes there when
    /// a later scan counts that line, until another move (A6W-120).
    missed: Option<(Option<usize>, usize)>,
}

impl View {
    /// The view of the document `doc` at `path` at its top, `height` lines high.
    pub(super) fn new(doc: u64, path: PathBuf, height: usize) -> Self {
        Self { doc, path, top: 0, row: 0, height, missed: None }
    }

    /// The number of the document in the registry.
    pub fn doc(&self) -> u64 {
        self.doc
    }

    /// The file of the document.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The line at the top of the screen.
    pub fn top(&self) -> usize {
        self.top
    }

    /// The line of the cursor.
    pub fn row(&self) -> usize {
        self.row
    }

    /// The line of a move `To` past the end that waits for a scan that counts it.
    pub fn missed(&self) -> Option<usize> {
        self.missed.map(|(_, row)| row)
    }

    /// The line that waits goes: a new open does not go to the place of an older one.
    pub(super) fn forget(&mut self) {
        self.missed = None;
    }

    /// The lines of the screen.
    pub fn lines(&self) -> Range<usize> {
        self.top..self.top + self.height
    }

    /// The view after the move `by`, if any, on a screen of `height` lines, in a document of
    /// `lines` lines.
    pub(super) fn moved(&mut self, by: Option<Move>, height: usize, lines: usize) {
        let last = lines.saturating_sub(1);
        self.height = height;
        // The line of a place that a later scan counted takes the view there; any other move
        // drops it.
        let by = match (by, self.missed) {
            (None, Some((top, row))) if row < lines => Some(Move::To { top, row }),
            (None, _) => None,
            (Some(by), _) => {
                self.missed = None;
                Some(by)
            }
        };
        match by {
            Some(Move::Lines(by)) => self.row = self.row.saturating_add_signed(by),
            Some(Move::Wheel { up, n }) => return self.wheel(if up { self.top.saturating_sub(n) } else { self.top.saturating_add(n) }, lines),
            Some(Move::Home) => self.row = 0,
            Some(Move::End) => self.row = last,
            Some(Move::To { top, row }) => {
                (self.top, self.row) = (top.unwrap_or(row.saturating_sub(JUMP_LEAD)), row);
                self.missed = (row >= lines).then_some((top, row));
            }
            None => {}
        }
        self.row = self.row.min(last);
        self.follow(lines);
    }

    /// The view at the line `top` after a turn of the wheel, within the document: the cursor goes
    /// with it as far as it must to stay on the screen with its margin.
    fn wheel(&mut self, top: usize, lines: usize) {
        let (margin, last) = (3.min(self.height / 4), lines.saturating_sub(1));
        self.top = top.min(lines.saturating_sub(self.height));
        let low = if self.top == 0 { 0 } else { self.top + margin };
        let high = if self.top + self.height >= lines { last } else { (self.top + self.height).saturating_sub(margin + 1) };
        self.row = self.row.max(low).min(high).min(last);
    }

    /// The view keeps the cursor on the screen with a margin, as the read view of a note does,
    /// and shows no line past the end that it could fill with a line of the document.
    fn follow(&mut self, lines: usize) {
        let margin = 3.min(self.height / 4);
        if self.row < self.top + margin {
            self.top = self.row.saturating_sub(margin);
        } else if self.row + margin >= self.top + self.height {
            self.top = self.row + margin + 1 - self.height;
        }
        self.top = self.top.min(lines.saturating_sub(self.height));
    }
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
