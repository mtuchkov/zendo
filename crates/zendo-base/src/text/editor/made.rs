//! The empty lines that a line end of write mode added: when the cursor leaves the empty line of
//! the line end untouched, they go, and the empty lines of the user stay (TEXT-27).
use super::Editor;
use super::block::blank;
use std::iter;

/// The empty line of the cursor after a line end, the version after it, and the count of the
/// empty lines that it added.
#[derive(Clone, Copy, Debug)]
pub(super) struct Made {
    row: usize,
    version: u64,
    added: usize,
}

/// The lines around the cursor before a line end: the first row, whether each line is empty, and
/// the count of all lines.
pub(super) struct Before {
    first: usize,
    empty: Vec<bool>,
    lines: usize,
}

impl Editor {
    /// The lines around the cursor before a line end: the line above it, the cursor line, and the
    /// empty lines around them.
    pub(super) fn before_line_end(&self) -> Before {
        let (top, row) = (self.row.saturating_sub(1), self.row);
        let first = (0..top)
            .rev()
            .take_while(|r| blank(&self.lines[*r]))
            .last()
            .unwrap_or(top);
        let last = (row + 1..self.lines.len())
            .take_while(|r| blank(&self.lines[*r]))
            .last()
            .unwrap_or(row);
        Before {
            first,
            empty: (first..=last).map(|r| blank(&self.lines[r])).collect(),
            lines: self.lines.len(),
        }
    }

    /// The line end `f` of prose; when it changed the text and left the cursor on an empty line,
    /// that line and the empty lines that `f` added are the lines of TEXT-27.
    pub(super) fn marking(&mut self, version: u64, f: impl FnOnce(&mut Self)) {
        let before = self.before_line_end();
        f(self);
        if self.version != version && blank(&self.lines[self.row]) {
            let added = self.added(&before);
            self.made = Some(Made {
                row: self.row,
                version: self.version,
                added,
            });
        }
    }

    /// The empty lines of the run of the cursor that were no empty lines before the line end: its
    /// lines but the empty lines that stood between the same lines of text before.
    fn added(&self, before: &Before) -> usize {
        let (start, end) = self.run(self.row);
        // The line of text under the run, in the lines of before: the line end changed only lines
        // above it.
        let under = (end + 1 + before.lines).saturating_sub(self.lines.len());
        let kept = (start..under)
            .filter(|r| {
                r.checked_sub(before.first)
                    .and_then(|i| before.empty.get(i))
                    == Some(&true)
            })
            .count();
        (end + 1 - start).saturating_sub(kept)
    }

    /// The first and the last line of the run of empty lines that holds the line `row`.
    fn run(&self, row: usize) -> (usize, usize) {
        let empty = |r: &usize| blank(&self.lines[*r]);
        let start = (0..row).rev().take_while(empty).last().unwrap_or(row);
        let end = (row + 1..self.lines.len())
            .take_while(empty)
            .last()
            .unwrap_or(row);
        (start, end)
    }

    /// The cursor left the empty line that `newline` made, with no change of the text since: the
    /// empty lines that the line end added go, the line of the cursor and the empty lines of the
    /// user stay (TEXT-27). True when a line went.
    pub fn leave_made_line(&mut self) -> bool {
        let Some(made) = self.made else {
            return false;
        };
        if made.version == self.version && self.row == made.row {
            return false;
        }
        self.made = None;
        if made.version != self.version || self.anchor.is_some() {
            return false;
        }
        let (start, end) = self.run(made.row);
        // The made line first, then the other empty lines of the run, from the last.
        let mut gone: Vec<usize> = iter::once(made.row)
            .chain((start..=end).rev().filter(|r| *r != made.row))
            .filter(|r| *r != self.row)
            .take(made.added)
            .collect();
        gone.sort_unstable_by(|a, b| b.cmp(a));
        for row in &gone {
            self.lines.remove(*row);
            if self.row > *row {
                self.row -= 1;
            }
        }
        self.col = self.col.min(self.len(self.row));
        if !gone.is_empty() {
            self.changed(start..start);
        }
        !gone.is_empty()
    }
}
