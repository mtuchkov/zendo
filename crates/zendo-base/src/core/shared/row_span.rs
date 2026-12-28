//! A row of write mode on the screen as a span of the source. A row of a joined paragraph can hold
//! the end of one source line and the start of the next; the row with the cursor shows its span as
//! source, so the wrap of the paragraph stays as in read mode. Plain data and pure functions: the
//! editor makes the spans of its rows, and the root moves the cursor by them.
use crate::text::editor;

/// One row on the screen and the source chars on it. The end of a source line inside the row is a
/// space at the position after its last char.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowSpan {
    /// The row on the screen, the head of the note included.
    pub row: usize,
    /// The space before the source chars: the indent of a continued list item.
    pub indent: usize,
    pub chars: Vec<((usize, usize), char)>,
    /// The position after the last char.
    pub end: (usize, usize),
}

/// The start of a row: the row of the view, the place in the source where it starts, and the
/// indent of the row.
pub type Start = (usize, (usize, usize), usize);

/// The spans of the rows that have a start: from the start of each row to the start of the next
/// one, but never into a line that starts on a later row (a hidden line, the next block). `lines`
/// are the source lines from the line `from` on, and `line_rows` the row of each of them: the
/// spans of a window of rows read only its lines.
pub fn spans(lines: &[String], from: usize, starts: &[Start], line_rows: &[usize]) -> Vec<RowSpan> {
    let all: Vec<usize> = (0..starts.len()).collect();
    spans_at(lines, from, (starts, line_rows), &all)
}

/// The spans of the rows of the starts `keep`, indices of `starts` in their order, as `spans` makes
/// them: only the chars that these rows reach are read, so a line of many rows costs the rows
/// kept, not its length (BUDGET-1).
pub fn spans_at(
    lines: &[String],
    from: usize,
    (starts, line_rows): (&[Start], &[usize]),
    keep: &[usize],
) -> Vec<RowSpan> {
    let end = from + lines.len();
    let next = |k: usize| starts.get(k + 1).map_or((end, 0), |s| s.1);
    let reached = reached_chars(lines, from, keep.iter().map(|&k| (starts[k].1, next(k))));
    keep.iter()
        .map(|&k| {
            let ((row, start, indent), next) = (starts[k], next(k));
            let (mut chars, (mut l, mut c)) = (Vec::new(), start);
            while (l, c) < next && (from..end).contains(&l) {
                let (lo, line) = &reached[l - from];
                if let Some(ch) = c.checked_sub(*lo).and_then(|i| line.get(i)) {
                    chars.push(((l, c), *ch));
                    c += 1;
                } else if l + 1 < end && line_rows.get(l + 1 - from).is_some_and(|r| *r <= row) {
                    chars.push(((l, c), ' '));
                    (l, c) = (l + 1, 0);
                } else {
                    break;
                }
            }
            RowSpan {
                row,
                indent,
                chars,
                end: (l, c),
            }
        })
        .collect()
}

/// The chars of `lines`, which start at the line `from`, that the rows from each start to the next
/// one in `rows` reach: for each line, the first place read and the chars from there to the last
/// place read, or to its end; none for a line that no row reaches. The chars of a line are made
/// once, not for each row or char of it (BUDGET-1).
fn reached_chars(
    lines: &[String],
    from: usize,
    rows: impl Iterator<Item = ((usize, usize), (usize, usize))>,
) -> Vec<(usize, Vec<char>)> {
    let end = from + lines.len();
    let mut reach: Vec<Option<(usize, usize)>> = vec![None; lines.len()];
    let parts = rows.flat_map(|((l, c), (nl, nc))| {
        (l.max(from)..nl.saturating_add(1).min(end)).map(move |line| {
            let lo = if line == l { c } else { 0 };
            (line, lo, if line == nl { nc } else { usize::MAX })
        })
    });
    for (line, lo, hi) in parts {
        let was = reach[line - from].get_or_insert((lo, hi));
        *was = (was.0.min(lo), was.1.max(hi));
    }
    let chars = |(lo, hi): (usize, usize), line: &String| {
        (
            lo,
            line.chars().skip(lo).take(hi.saturating_sub(lo)).collect(),
        )
    };
    reach
        .iter()
        .zip(lines)
        .map(|(reach, line)| reach.map_or((0, Vec::new()), |r| chars(r, line)))
        .collect()
}

impl RowSpan {
    /// The source text of the row.
    pub fn text(&self) -> String {
        let s: String = self.chars.iter().map(|(_, ch)| *ch).collect();
        format!("{}{}", " ".repeat(self.indent), s.trim_end())
    }

    /// The column of a source position on the row.
    pub fn x_of(&self, pos: (usize, usize)) -> usize {
        self.indent
            + self
                .chars
                .iter()
                .take_while(|(p, _)| *p < pos)
                .map(|(_, ch)| editor::char_width(*ch))
                .sum::<usize>()
    }

    /// The source position of the char at a column that is no space; none past the end of the row.
    pub fn char_at(&self, x: usize) -> Option<(usize, usize)> {
        let mut w = self.indent;
        let at = self.chars.iter().find(|(_, ch)| {
            w += editor::char_width(*ch);
            w > x
        });
        at.filter(|(_, ch)| !ch.is_whitespace() && x >= self.indent)
            .map(|(p, _)| *p)
    }

    /// The source position at a column: the char there, or the last place on the row.
    pub fn at_x(&self, x: usize) -> (usize, usize) {
        let mut w = self.indent;
        for (p, ch) in &self.chars {
            let cw = editor::char_width(*ch);
            if w + cw > x {
                return *p;
            }
            w += cw;
        }
        match self.chars.last() {
            // A row that breaks at a space: the place before the next row.
            Some((p, ch)) if ch.is_whitespace() => *p,
            _ => self.end,
        }
    }
}

/// The span with the cursor: the one that starts last at or before it in the source, the later
/// one of two that start there. The spans go by the rows on the screen, which is not the order of
/// the source where the head shows a title that comes after the front matter (NOTE-32, #74).
pub fn cursor_span(spans: &[RowSpan], pos: (usize, usize)) -> Option<usize> {
    let start = |s: &RowSpan| s.chars.first().map_or(s.end, |c| c.0);
    spans
        .iter()
        .enumerate()
        .filter(|(_, s)| start(s) <= pos)
        .max_by_key(|(_, s)| start(s))
        .map(|(k, _)| k)
        .or((!spans.is_empty()).then_some(0))
}

/// The rows of write mode of a window as the root needs them to decide: the spans of the rows with
/// a start, the rows of the view in all, and the row of the view of each source line from the line
/// `line0`. No row of the text: the editor draws those (MODEL-7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WrittenRows {
    pub spans: Vec<RowSpan>,
    pub total: usize,
    pub line0: usize,
    pub line_rows: Vec<usize>,
}

impl WrittenRows {
    /// The row of the view of the source line `line`, none outside the rows of the window.
    pub fn line_row(&self, line: usize) -> Option<usize> {
        line.checked_sub(self.line0)
            .and_then(|k| self.line_rows.get(k))
            .copied()
    }
}

#[cfg(test)]
#[path = "row_span_tests.rs"]
mod tests;
