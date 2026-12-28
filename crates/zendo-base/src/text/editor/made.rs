//! The empty lines that a line end of write mode made: when the cursor leaves the empty line of
//! the line end untouched, they go; the empty lines of the user stay, and so does one empty line
//! between two lines of text that the line end parted (TEXT-27).
use super::Editor;
use super::block::blank;
use std::iter;

/// The empty line of the cursor after a line end, the version after it, the count of the empty
/// lines that it made, and whether one empty line stays: the run of empty lines stands between
/// two lines of text that were not next to each other before.
#[derive(Clone, Copy, Debug)]
pub(super) struct Made {
    row: usize,
    version: u64,
    made: usize,
    keep: bool,
}

/// The lines around the cursor before a line end: the first row, whether each line is empty, and
/// the count of all lines.
struct Before {
    first: usize,
    empty: Vec<bool>,
    lines: usize,
}

impl Editor {
    /// The lines around the cursor before a line end: the line above it, the cursor line, and the
    /// empty lines around them.
    fn before_line_end(&self) -> Before {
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
    /// that line and the empty lines that `f` made are the lines of TEXT-27.
    pub(super) fn marking(&mut self, version: u64, f: impl FnOnce(&mut Self)) {
        let before = self.before_line_end();
        f(self);
        if self.version != version && blank(&self.lines[self.row]) {
            let (made, keep) = self.made_lines(&before);
            self.made = Some(Made {
                row: self.row,
                version: self.version,
                made,
                keep,
            });
        }
    }

    /// The empty lines of the run of the cursor that were no empty lines before the line end: its
    /// lines but the empty lines that stood between the same lines of text before; and whether
    /// the run stands between two lines of text that were not next to each other before.
    fn made_lines(&self, before: &Before) -> (usize, bool) {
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
        let between = start > 0 && end + 1 < self.lines.len() && under > start;
        ((end + 1 - start).saturating_sub(kept), between)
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
    /// empty lines that the line end made go; the line of the cursor, the empty lines of the user
    /// and one empty line between two lines of text that it parted stay (TEXT-27). True when a
    /// line went.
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
            .take(made.made.min(end + 1 - start - usize::from(made.keep)))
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
