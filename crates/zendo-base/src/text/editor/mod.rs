//! A plain-text editor with soft wrap, made for prose.

mod block;
mod date;
mod edit;
mod fence;
mod history;
mod list;
mod marks;
mod motion;
mod paragraph;
mod select;
mod touched;
mod wrap;

pub use date::{DateFormat, DateKey, DatePick};
pub use history::{History, SPARE_FROM, lines_joined};
use std::ops::Range;
pub use touched::Since;
use unicode_width::UnicodeWidthChar;

/// A tab shows as this many spaces.
pub const TAB_WIDTH: usize = 4;

/// The columns of a char on the screen: a tab is TAB_WIDTH.
pub fn char_width(c: char) -> usize {
    if c == '\t' {
        TAB_WIDTH
    } else {
        c.width().unwrap_or(0)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Editor {
    pub lines: Vec<String>,
    /// Cursor: logical line and char index in that line.
    pub row: usize,
    pub col: usize,
    /// Remembered visual column for up/down moves.
    pub want_x: Option<usize>,
    pub dirty: bool,
    /// The other end of the selection: (line, char). The cursor is the first end.
    pub anchor: Option<(usize, usize)>,
    /// The date selector, while it is on (TEXT-16).
    pub date: Option<DatePick>,
    /// The loglet of undo and redo (UNDO-2).
    history: History,
    /// The version of the text: each change of the text makes it greater (DOC-1).
    version: u64,
    /// The lines that the changes of the last versions touched (DOC-7).
    touched: touched::Touched,
    /// The empty line that the last line end of write mode made, and the version after it
    /// (TEXT-27).
    made: Option<(usize, u64)>,
}

/// One visual row: logical line index and its char range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seg {
    pub line: usize,
    pub start: usize,
    pub end: usize,
}

impl Editor {
    pub fn new(text: &str) -> Self {
        let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        Self {
            history: History::of_editor(text),
            touched: touched::Touched::new(lines.len()),
            lines,
            ..Default::default()
        }
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    pub fn is_empty(&self) -> bool {
        self.lines.len() == 1 && self.lines[0].is_empty()
    }

    /// Empty the editor; give the text.
    pub fn take(&mut self) -> String {
        let t = self.text();
        *self = Editor::new("");
        t
    }

    fn char_at(&self, row: usize, col: usize) -> Option<char> {
        self.lines.get(row)?.chars().nth(col)
    }

    fn text_between(&self, a: (usize, usize), b: (usize, usize)) -> String {
        let mut e = self.clone();
        e.anchor = Some(a);
        e.row = b.0;
        e.col = b.1;
        e.selected_text().unwrap_or_default()
    }

    fn len(&self, row: usize) -> usize {
        self.lines[row].chars().count()
    }

    fn byte(&self, row: usize, col: usize) -> usize {
        self.lines[row]
            .char_indices()
            .nth(col)
            .map(|(b, _)| b)
            .unwrap_or(self.lines[row].len())
    }

    /// A change of the text in the lines `lines` of the new text (DOC-7).
    fn touch(&mut self, lines: Range<usize>) {
        self.dirty = true;
        self.want_x = None;
        self.touch_lines(lines);
    }

    /// The version of the text: each change makes it greater (DOC-1). It is the version of a
    /// document in the editors of documents (the note pane, the float); the chat input does not
    /// keep it. A cache keyed by it is keyed by the editor too: each float starts its own.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// The editor of a new text that takes the place of one with the version `before`: its
    /// version goes on from there (DOC-1).
    pub fn after(mut self, before: u64) -> Self {
        self.history.renumber(self.version, before + 1);
        self.version = before + 1;
        // No change of a version before it is known.
        self.touched = touched::Touched::new(self.lines.len());
        self
    }

    /// A change of the lines `lines` that the editor made with no edit of its own: the text has a
    /// new version (DOC-1), and the lines before and after them are the ones of before (DOC-7).
    fn changed(&mut self, lines: Range<usize>) {
        self.dirty = true;
        self.touch_lines(lines);
    }

    /// The text with its end trimmed as `str::trim_end` trims it, or with only the empty lines at its
    /// end taken away when `only_lines`: the lines before stay, with no copy, and the change names
    /// only the lines at the end (DOC-7, BUDGET-1). True when the text changed.
    pub fn trim_text_end(&mut self, only_lines: bool) -> bool {
        let trimmed = |l: &str| {
            if only_lines {
                l.len()
            } else {
                l.trim_end().len()
            }
        };
        let keep = self
            .lines
            .iter()
            .rposition(|l| trimmed(l) > 0)
            .map_or(1, |i| i + 1);
        let end = trimmed(&self.lines[keep - 1]);
        if keep == self.lines.len() && end == self.lines[keep - 1].len() {
            return false;
        }
        self.lines.truncate(keep);
        self.lines[keep - 1].truncate(end);
        self.changed(keep - 1..keep);
        true
    }

    /// The line `row` set to `text` from outside the editor: the text has a new version (DOC-1),
    /// and the change names that row, so that no caller names a wrong range (DOC-7, D21-1). False
    /// when there is no such row.
    pub fn set_line(&mut self, row: usize, text: String) -> bool {
        let Some(line) = self.lines.get_mut(row) else {
            return false;
        };
        *line = text;
        self.changed(row..row + 1);
        true
    }

    /// Soft-wrap every line into visual rows.
    pub fn segments(&self, width: usize) -> Vec<Seg> {
        let mut out = Vec::new();
        for (i, line) in self.lines.iter().enumerate() {
            for (start, end) in wrap_line(line, width) {
                out.push(Seg {
                    line: i,
                    start,
                    end,
                });
            }
        }
        out
    }

    /// Cursor position as (visual row, x).
    pub fn cursor_visual(&self, segs: &[Seg], _width: usize) -> (usize, usize) {
        let chars: Vec<char> = self.lines[self.row].chars().collect();
        let mut best = 0;
        for (i, s) in segs.iter().enumerate() {
            if s.line == self.row
                && self.col >= s.start
                && (self.col < s.end || self.col == s.end && (s.end == chars.len()))
            {
                best = i;
                break;
            }
            if s.line == self.row {
                best = i;
            }
        }
        let s = segs[best];
        let x = chars[s.start..self.col.min(chars.len()).max(s.start)]
            .iter()
            .map(|c| char_width(*c))
            .sum();
        (best, x)
    }
}

/// Greedy word wrap of one line into char ranges.
pub fn wrap_line(line: &str, width: usize) -> Vec<(usize, usize)> {
    let width = width.max(4);
    let chars: Vec<char> = line.chars().collect();
    if chars.is_empty() {
        return vec![(0, 0)];
    }
    let mut out = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let mut w = 0;
        let mut end = start;
        let mut last_space = None;
        while end < chars.len() {
            let cw = char_width(chars[end]);
            if w + cw > width {
                break;
            }
            if chars[end] == ' ' {
                last_space = Some(end)
            }
            w += cw;
            end += 1;
        }
        if end < chars.len()
            && let Some(sp) = last_space.filter(|sp| *sp > start)
        {
            end = sp + 1;
        }
        out.push((start, end));
        start = end;
    }
    out
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "select_tests.rs"]
mod select_tests;

#[cfg(test)]
#[path = "list_tests.rs"]
mod list_tests;

#[cfg(test)]
#[path = "paragraph_tests.rs"]
mod paragraph_tests;

#[cfg(test)]
#[path = "paragraph_props_tests.rs"]
mod paragraph_props_tests;

#[cfg(test)]
#[path = "fence_tests.rs"]
mod fence_tests;

#[cfg(test)]
#[path = "date_tests.rs"]
mod date_tests;

#[cfg(test)]
#[path = "history_tests.rs"]
mod history_tests;

#[cfg(test)]
#[path = "version_tests.rs"]
mod version_tests;
