//! The soft wrap of the editor: each line in visual rows of a width, and the place of the cursor
//! in them. A caller can name ranges of a line that a row keeps whole, as the chat input does with
//! its chips (CLAUDE-70).
use super::{Editor, Seg, char_width};

/// The ranges of a line, in chars, that the wrap keeps whole: `(start, end)`, end after the last
/// char of the range.
pub type Kept = fn(&str) -> Vec<(usize, usize)>;

/// No range of a line is kept whole: the wrap of a note.
pub(super) fn none_kept(_: &str) -> Vec<(usize, usize)> {
    Vec::new()
}

impl Editor {
    /// Soft-wrap every line into visual rows.
    pub fn segments(&self, width: usize) -> Vec<Seg> {
        self.segments_kept(width, none_kept)
    }

    /// Soft-wrap every line into visual rows, each range that `kept` gives of a line on one row
    /// while it fits a row (CLAUDE-70).
    pub fn segments_kept(&self, width: usize, kept: Kept) -> Vec<Seg> {
        self.lines
            .iter()
            .enumerate()
            .flat_map(|(line, text)| {
                wrap_line_kept(text, width, &kept(text))
                    .into_iter()
                    .map(move |(start, end)| Seg { line, start, end })
            })
            .collect()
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
    wrap_line_kept(line, width, &[])
}

/// Greedy word wrap of one line into char ranges, where a row breaks after a space and at the
/// edges of the ranges `kept`, never in one: a kept range that does not fit the rest of a row
/// starts the next row (CLAUDE-70). A word or a kept range wider than a whole row is cut where
/// the row is full. Each range is read once for the line, not at each char.
pub fn wrap_line_kept(line: &str, width: usize, kept: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let width = width.max(4);
    let chars: Vec<char> = line.chars().collect();
    if chars.is_empty() {
        return vec![(0, 0)];
    }
    let marks = Marks::of(chars.len(), kept);
    let mut out = Vec::new();
    let mut start = 0;
    while start < chars.len() {
        let end = row_end(&chars, start, width, &marks);
        out.push((start, end));
        start = end;
    }
    out
}

/// For each place between two chars of a line, `0..=len`: whether it is an edge of a kept range,
/// and whether it is inside one.
struct Marks {
    edge: Vec<bool>,
    inside: Vec<bool>,
}

impl Marks {
    fn of(len: usize, kept: &[(usize, usize)]) -> Marks {
        let (mut edge, mut inside) = (vec![false; len + 1], vec![false; len + 1]);
        for &(a, b) in kept {
            [a, b]
                .into_iter()
                .filter(|&i| i <= len)
                .for_each(|i| edge[i] = true);
            inside
                .iter_mut()
                .take(b.min(len + 1))
                .skip(a + 1)
                .for_each(|i| *i = true);
        }
        Marks { edge, inside }
    }
}

/// The end of the row of `chars` that starts at `start`: as many chars as fit `width` cells, back
/// to the last break after a space or at the edge of a kept range when the line goes on. A space
/// in a kept range is no break; the first char of the row is no break either.
fn row_end(chars: &[char], start: usize, width: usize, marks: &Marks) -> usize {
    let (mut w, mut end, mut brk) = (0, start, None);
    while end < chars.len() {
        if end > start && marks.edge[end] {
            brk = Some(end);
        }
        let cw = char_width(chars[end]);
        if w + cw > width {
            break;
        }
        if chars[end] == ' ' && end > start && !marks.inside[end + 1] {
            brk = Some(end + 1);
        }
        w += cw;
        end += 1;
    }
    match brk {
        Some(b) if end < chars.len() => b,
        _ => end,
    }
}

#[cfg(test)]
#[path = "rows_tests.rs"]
mod tests;
