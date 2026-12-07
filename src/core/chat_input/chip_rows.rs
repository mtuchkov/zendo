//! The rows of the chip window: each line of its text wraps at the width of the window, counted in
//! the cells of the screen, and the scroll is a row of a line, so that each key reaches each row of
//! a long line (CLAUDE-48, CLAUDE-50, W2R-8, W2R-9).
use super::ChipView;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const ZWJ: char = '\u{200D}';

/// A move of the scroll of the chip window (CLAUDE-50).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChipMove {
    /// Rows down, or up for a negative number.
    Rows(isize),
    Top,
    Bottom,
}

/// The marks of `line` from the byte `from`: a char with the chars of no width after it, and with
/// the char after a zero width joiner, draw in one place. Each mark: its first byte, its end, its
/// cells, and true for white space. A mark with a control char takes no cell, as on the screen.
fn marks(line: &str, from: usize) -> impl Iterator<Item = (usize, usize, usize, bool)> + '_ {
    let mut chars = line[from..].char_indices().map(move |(i, c)| (from + i, c)).peekable();
    std::iter::from_fn(move || {
        let (start, first) = chars.next()?;
        let (mut end, mut prev) = (start + first.len_utf8(), first);
        while let Some((i, c)) = chars.next_if(|&(_, c)| prev == ZWJ || (c.width() == Some(0) && !c.is_control())) {
            (end, prev) = (i + c.len_utf8(), c);
        }
        let mark = &line[start..end];
        let cells = match mark.len() == first.len_utf8() {
            true => first.width().unwrap_or(0),
            false if mark.contains(char::is_control) => 0,
            false => mark.width(),
        };
        Some((start, end, cells, first.is_whitespace()))
    })
}

/// The end of the row of `line` that starts at the byte `from`, in `width` cells: the row breaks
/// after its last white space, or in a word that is longer than the row.
fn row_end(line: &str, from: usize, width: usize) -> usize {
    ascii_row_end(line.as_bytes(), from, width).unwrap_or_else(|| marks_row_end(line, from, width))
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
/// are printable ASCII, a cell each, so that no mark joins them: the same end as `row_end` finds,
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
        let width = width.max(1);
        let to = match by {
            ChipMove::Top => Some((0, 0)),
            ChipMove::Bottom => self.lines.len().checked_sub(1).and_then(|l| rows_of(&self.lines[l].0, 0, width).last().map(|(s, _)| (l, s))),
            ChipMove::Rows(n) if n >= 0 => self.rows_at(self.scroll, self.at, width).take(n.unsigned_abs().saturating_add(1)).last().map(|(l, s, _)| (l, s)),
            ChipMove::Rows(n) => self.rows_before(width).take(n.unsigned_abs()).last(),
        };
        if let Some((line, at)) = to {
            (self.scroll, self.at) = (line, at);
        }
    }

    /// The rows above the row of the scroll, the nearest first: the line and the first byte of
    /// each. A row of the scroll that a new width cut in two counts the part above it.
    fn rows_before(&self, width: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        let starts = move |l: usize| rows_of(&self.lines[l].0, 0, width).map(move |(s, _)| (l, s));
        let here = (self.scroll < self.lines.len()).then(|| starts(self.scroll).take_while(|(_, s)| *s < self.at).collect::<Vec<_>>());
        let above = (0..self.scroll.min(self.lines.len())).rev().flat_map(move |l| starts(l).collect::<Vec<_>>().into_iter().rev());
        here.unwrap_or_default().into_iter().rev().chain(above)
    }
}

#[cfg(test)]
#[path = "chip_rows_tests.rs"]
mod tests;
