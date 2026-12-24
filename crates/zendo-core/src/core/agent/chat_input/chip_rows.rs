//! The rows of the chip window: each line of its text wraps at the width of the window, counted in
//! the cells of the screen, and the scroll is a row of a line, so that each key reaches each row of
//! a long line (CLAUDE-48, CLAUDE-50, W2R-8, W2R-9).
use super::ChipView;
use ratatui::buffer::CellWidth;
use std::collections::VecDeque;
use std::iter;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthChar;

/// The row starts of the last lines that the moves up wrapped, each at its width, which they use
/// again (W2R-13, W2R-15): the line of the scroll and the line above it. A copy of the state, not a
/// part of it: two windows are equal without it.
#[derive(Clone, Debug, Default)]
pub struct RowStarts {
    kept: VecDeque<(usize, usize, Vec<usize>)>,
    /// The lines that the window wrapped for its moves up: a test sees that a move up does not
    /// wrap its line again.
    made: usize,
}

/// The lines whose row starts the window keeps.
const KEPT_LINES: usize = 2;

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
/// in one place each (W2R-12): the oracle of the tests of `row_end`. Each mark: its first byte,
/// its end, its cells, and true for white space.
#[cfg(test)]
fn marks(line: &str, from: usize) -> impl Iterator<Item = (usize, usize, usize, bool)> + '_ {
    line[from..].grapheme_indices(true).map(move |(i, mark)| {
        (
            from + i,
            from + i + mark.len(),
            cells(mark),
            mark.starts_with(char::is_whitespace),
        )
    })
}

/// The cells of a cluster as ratatui draws it (`cell_width`, also for a halfwidth sound mark,
/// W2R-16); none for a cluster with a control char: the screen draws none.
fn cells(mark: &str) -> usize {
    if mark.contains(char::is_control) {
        0
    } else {
        usize::from(CellWidth::cell_width(mark))
    }
}

/// The end of the row of `line` that starts at the byte `from`, in `width` cells: the row breaks
/// after its last white space, or in a word that is longer than the row.
fn row_end(line: &str, from: usize, width: usize) -> usize {
    ascii_row_end(line.as_bytes(), from, width)
        .or_else(|| simple_row_end(line, from, width))
        .unwrap_or_else(|| mixed_row_end(line, from, width))
}

/// A char that is a cluster of its own and that joins no char before it: a letter of Latin,
/// Greek or Cyrillic, kana, a CJK ideograph or a Hangul syllable, with the cells of the char.
fn simple(c: char) -> bool {
    matches!(c, ' '..='~' | '\u{a0}'..='\u{ac}' | '\u{ae}'..='\u{2af}' | '\u{370}'..='\u{482}' | '\u{48a}'..='\u{52f}' | '\u{3041}'..='\u{3096}' | '\u{30a1}'..='\u{30fa}' | '\u{4e00}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}')
}

/// The end of the row that `row_end` finds, where the row and the two chars after it are simple
/// chars, each a cluster: with no look ahead at each char (BUDGET-1, W2R-13). None for other text.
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
            return Some(if c.is_whitespace() {
                end
            } else {
                space.unwrap_or(i)
            });
        }
        cells += w;
        space = if c.is_whitespace() { Some(end) } else { space };
    }
    Some(line.len())
}

/// The end of the row that `row_end` finds, mark by mark. A simple char before another one is a
/// cluster of its own and takes no work of the clusters (BUDGET-1, W2R-13, W2R-15).
fn mixed_row_end(line: &str, from: usize, width: usize) -> usize {
    let (mut cells_used, mut space) = (0, None);
    let mut chars = line[from..]
        .char_indices()
        .map(|(i, c)| (from + i, c))
        .peekable();
    while let Some((at, c)) = chars.next() {
        let (end, w, white) = match simple(c) && chars.peek().is_none_or(|(_, next)| simple(*next))
        {
            true => (at + c.len_utf8(), c.width().unwrap_or(0), c.is_whitespace()),
            false => {
                let mark = line[at..].graphemes(true).next().unwrap_or_default();
                while chars.next_if(|(i, _)| *i < at + mark.len()).is_some() {}
                (
                    at + mark.len(),
                    cells(mark),
                    mark.starts_with(char::is_whitespace),
                )
            }
        };
        if cells_used + w > width && cells_used > 0 {
            return if white { end } else { space.unwrap_or(at) };
        }
        cells_used += w;
        space = if white { Some(end) } else { space };
    }
    line.len()
}

/// The end of the row that `row_end` finds, from the clusters of the line: the oracle of the tests.
#[cfg(test)]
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
        Some(_) => ahead[..width]
            .iter()
            .rposition(|b| *b == b' ')
            .map_or(from + width, |i| from + i + 1),
    })
}

/// The rows of `line` from the byte `from`: the first byte and the end of each. An empty line has
/// one empty row.
fn rows_of(line: &str, from: usize, width: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
    let first = (from < line.len() || line.is_empty()).then(|| (from, row_end(line, from, width)));
    iter::successors(first, move |&(_, end)| {
        (end < line.len()).then(|| (end, row_end(line, end, width)))
    })
}

impl ChipView {
    /// The rows of the text of the window at `width` cells, counted up to `most` (BUDGET-1).
    pub fn wrapped_rows(&self, width: usize, most: usize) -> usize {
        self.rows_at(0, 0, width).take(most).count()
    }

    /// The rows of the text at `width` cells from the byte `at` of the line `line`: the line of
    /// each, its first byte and its end.
    pub fn rows_at(
        &self,
        line: usize,
        at: usize,
        width: usize,
    ) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
        let width = width.max(1);
        (line..self.lines.len()).flat_map(move |l| {
            rows_of(&self.lines[l].0, if l == line { at } else { 0 }, width)
                .map(move |(s, e)| (l, s, e))
        })
    }

    /// The text of the rows that show in `width` × `height` cells, from the row of the scroll, and
    /// true for a dim line. A frame works in the size of the window, not of its text (BUDGET-1).
    pub fn shown(&self, width: usize, height: usize) -> impl Iterator<Item = (&str, bool)> {
        self.rows_at(self.scroll, self.at, width)
            .take(height)
            .map(|(l, s, e)| (&self.lines[l].0[s..e], self.lines[l].1))
    }

    /// Move the scroll of the text, in rows of `width` cells: at most to the last row, at least to
    /// the first one (CLAUDE-50).
    pub(in crate::core) fn scroll_rows(&mut self, by: ChipMove, width: usize) {
        let (width, last) = (width.max(1), self.lines.len().saturating_sub(1));
        let to = match by {
            _ if self.lines.is_empty() => None,
            ChipMove::Top => Some((0, 0)),
            ChipMove::Bottom => self.starts_of(last, width).last().map(|s| (last, *s)),
            ChipMove::Rows(n) if n >= 0 => self
                .rows_at(self.scroll, self.at, width)
                .take(n.unsigned_abs().saturating_add(1))
                .last()
                .map(|(l, s, _)| (l, s)),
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
            // At the first byte of a line no row of it is above: the line is not wrapped (W2R-15).
            let before = if at == 0 {
                0
            } else {
                self.starts_of(line, width).partition_point(|&s| s < at)
            };
            if n <= before {
                return (line, self.starts_of(line, width)[before - n]);
            }
            if line == 0 {
                return (0, 0);
            }
            (n, line, at) = (n - before, line - 1, usize::MAX);
        }
    }

    /// The row starts of the line `line` at `width`, kept for the next moves (W2R-13, W2R-15).
    fn starts_of(&mut self, line: usize, width: usize) -> &[usize] {
        let kept = &mut self.starts.kept;
        let at = match kept.iter().position(|(l, w, _)| (*l, *w) == (line, width)) {
            Some(at) => at,
            None => {
                if kept.len() == KEPT_LINES {
                    kept.pop_front();
                }
                kept.push_back((
                    line,
                    width,
                    rows_of(&self.lines[line].0, 0, width)
                        .map(|(s, _)| s)
                        .collect(),
                ));
                self.starts.made += 1;
                kept.len() - 1
            }
        };
        &self.starts.kept[at].2
    }
}

#[cfg(test)]
#[path = "chip_rows_tests.rs"]
mod tests;
