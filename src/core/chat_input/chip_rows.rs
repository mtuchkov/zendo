//! The rows of the chip window: each line of its text wraps at the width of the window, counted in
//! the cells of the screen, and the scroll is a row of a line, so that each key reaches each row of
//! a long line (CLAUDE-48, CLAUDE-50, W2R-8, W2R-9).
use super::ChipView;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// The row starts of one line at one width, which the moves up use again (W2R-13). A copy of the
/// state, not a part of it: two windows are equal without it.
#[derive(Clone, Debug, Default)]
pub struct RowStarts {
    line: usize,
    width: usize,
    starts: Vec<usize>,
    /// The lines that the window wrapped for its moves up: a test sees that a move up does not
    /// wrap its line again.
    made: usize,
}

impl PartialEq for RowStarts {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

/// A move of the scroll of the chip window (CLAUDE-50).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChipMove {
    /// Rows down, or up for a negative number.
    Rows(isize),
    Top,
    Bottom,
}

/// The marks of `line` from the byte `from`: its extended grapheme clusters, which the screen draws
/// in one place each (W2R-12). Each mark: its first byte, its end, its cells as ratatui draws
/// them, and true for white space. A mark with a control char takes no cell: the screen draws none.
fn marks(line: &str, from: usize) -> impl Iterator<Item = (usize, usize, usize, bool)> + '_ {
    line[from..].grapheme_indices(true).map(move |(i, mark)| {
        let cells = if mark.contains(char::is_control) { 0 } else { mark.width() };
        (from + i, from + i + mark.len(), cells, mark.starts_with(char::is_whitespace))
    })
}

/// The end of the row of `line` that starts at the byte `from`, in `width` cells: the row breaks
/// after its last white space, or in a word that is longer than the row.
fn row_end(line: &str, from: usize, width: usize) -> usize {
    ascii_row_end(line.as_bytes(), from, width).or_else(|| simple_row_end(line, from, width)).unwrap_or_else(|| marks_row_end(line, from, width))
}

/// A char that is a cluster of its own and that joins no char before it: a letter of Latin,
/// Greek or Cyrillic, kana, a CJK ideograph or a Hangul syllable, with the cells of the char.
fn simple(c: char) -> bool {
    matches!(c, ' '..='~' | '\u{a0}'..='\u{ac}' | '\u{ae}'..='\u{2af}' | '\u{370}'..='\u{482}' | '\u{48a}'..='\u{52f}' | '\u{3041}'..='\u{3096}' | '\u{30a1}'..='\u{30fa}' | '\u{4e00}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}')
}

/// The end of the row that `row_end` finds, where the row and the two chars after it are simple
/// chars, each a cluster: without the work of the clusters (BUDGET-1, W2R-13). None for other
/// text.
fn simple_row_end(line: &str, from: usize, width: usize) -> Option<usize> {
    let (mut cells, mut space) = (0, None);
    let mut chars = line[from..].char_indices().map(|(i, c)| (from + i, c));
    while let Some((i, c)) = chars.next() {
        let w = c.width().filter(|_| simple(c))?;
        let end = i + c.len_utf8();
        if cells + w > width && cells > 0 {
            if chars.next().is_some_and(|(_, next)| !simple(next)) {
                return None;
            }
            return Some(if c.is_whitespace() { end } else { space.unwrap_or(i) });
        }
        cells += w;
        space = if c.is_whitespace() { Some(end) } else { space };
    }
    Some(line.len())
}

/// The end of the row that `row_end` finds, from the marks of the line.
fn marks_row_end(line: &str, from: usize, width: usize) -> usize {
    let (mut cells, mut space) = (0, None);
    for (start, end, w, white) in marks(line, from) {
        if cells + w > width && cells > 0 {
            return if white { end } else { space.unwrap_or(start) };
        }
        cells += w;
        space = if white { Some(end) } else { space };
    }
    line.len()
}

/// The end of the row that starts at the byte `from`, where the row and the two chars after it
/// are printable ASCII, a cell each, so that no cluster joins them: the same end as `row_end` finds,
/// without the work of the marks. None for other text.
fn ascii_row_end(bytes: &[u8], from: usize, width: usize) -> Option<usize> {
    let ahead = &bytes[from..bytes.len().min(from + width + 2)];
    if !ahead.iter().all(|b| (b' '..=b'~').contains(b)) {
        return None;
    }
    Some(match ahead.get(width) {
        None => bytes.len(),
        Some(b' ') => from + width + 1,
        Some(_) => ahead[..width].iter().rposition(|b| *b == b' ').map_or(from + width, |i| from + i + 1),
    })
}

/// The rows of `line` from the byte `from`: the first byte and the end of each. An empty line has
/// one empty row.
fn rows_of(line: &str, from: usize, width: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
    let first = (from < line.len() || line.is_empty()).then(|| (from, row_end(line, from, width)));
    std::iter::successors(first, move |&(_, end)| (end < line.len()).then(|| (end, row_end(line, end, width))))
}

impl ChipView {
    /// The rows of the text at `width` cells from the byte `at` of the line `line`: the line of
    /// each, its first byte and its end.
    pub fn rows_at(&self, line: usize, at: usize, width: usize) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
        let width = width.max(1);
        (line..self.lines.len()).flat_map(move |l| rows_of(&self.lines[l].0, if l == line { at } else { 0 }, width).map(move |(s, e)| (l, s, e)))
    }

    /// The text of the rows that show in `width` × `height` cells, from the row of the scroll, and
    /// true for a dim line. A frame works in the size of the window, not of its text (BUDGET-1).
    pub fn shown(&self, width: usize, height: usize) -> impl Iterator<Item = (&str, bool)> {
        self.rows_at(self.scroll, self.at, width).take(height).map(|(l, s, e)| (&self.lines[l].0[s..e], self.lines[l].1))
    }

    /// Move the scroll of the text, in rows of `width` cells: at most to the last row, at least to
    /// the first one (CLAUDE-50).
    pub(crate) fn scroll_rows(&mut self, by: ChipMove, width: usize) {
        let (width, last) = (width.max(1), self.lines.len().saturating_sub(1));
        let to = match by {
            _ if self.lines.is_empty() => None,
            ChipMove::Top => Some((0, 0)),
            ChipMove::Bottom => self.starts_of(last, width).last().map(|s| (last, *s)),
            ChipMove::Rows(n) if n >= 0 => self.rows_at(self.scroll, self.at, width).take(n.unsigned_abs().saturating_add(1)).last().map(|(l, s, _)| (l, s)),
            ChipMove::Rows(n) => Some(self.back(n.unsigned_abs(), width)),
        };
        if let Some((line, at)) = to {
            (self.scroll, self.at) = (line, at);
        }
    }

    /// The row `n` rows above the row of the scroll, or the first row. A row of the scroll that a
    /// new width cut in two counts the part above it.
    fn back(&mut self, mut n: usize, width: usize) -> (usize, usize) {
        let (mut line, mut at) = (self.scroll.min(self.lines.len() - 1), self.at);
        loop {
            let starts = self.starts_of(line, width);
            let before = starts.partition_point(|&s| s < at);
            if n <= before {
                return (line, starts[before - n]);
            }
            if line == 0 {
                return (0, 0);
            }
            (n, line, at) = (n - before, line - 1, usize::MAX);
        }
    }

    /// The row starts of the line `line` at `width`, kept for the next move (W2R-13).
    fn starts_of(&mut self, line: usize, width: usize) -> &[usize] {
        let kept = &self.starts;
        if kept.starts.is_empty() || kept.line != line || kept.width != width {
            let made = self.starts.made + 1;
            self.starts = RowStarts { line, width, starts: rows_of(&self.lines[line].0, 0, width).map(|(s, _)| s).collect(), made };
        }
        &self.starts.starts
    }
}

#[cfg(test)]
#[path = "chip_rows_tests.rs"]
mod tests;
