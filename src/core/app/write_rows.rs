//! Write mode: each row on the screen as a span of the source. A row of a joined paragraph can hold
//! the end of one source line and the start of the next; the row with the cursor shows its span as
//! source, so the wrap of the paragraph stays as in read mode.
use super::*;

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
    spans_at(lines, from, (starts, line_rows), &(0..starts.len()).collect::<Vec<_>>())
}

/// The spans of the rows of the starts `keep`, indices of `starts` in their order, as `spans` makes
/// them: only the chars that these rows reach are read, so a line of many rows costs the rows
/// kept, not its length (BUDGET-1).
pub fn spans_at(lines: &[String], from: usize, (starts, line_rows): (&[Start], &[usize]), keep: &[usize]) -> Vec<RowSpan> {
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
            RowSpan { row, indent, chars, end: (l, c) }
        })
        .collect()
}

/// The chars of `lines`, which start at the line `from`, that the rows from each start to the next
/// one in `rows` reach: for each line, the first place read and the chars from there to the last
/// place read, or to its end; none for a line that no row reaches. The chars of a line are made
/// once, not for each row or char of it (BUDGET-1).
fn reached_chars(lines: &[String], from: usize, rows: impl Iterator<Item = ((usize, usize), (usize, usize))>) -> Vec<(usize, Vec<char>)> {
    let end = from + lines.len();
    let mut reach: Vec<Option<(usize, usize)>> = vec![None; lines.len()];
    let parts = rows.flat_map(|((l, c), (nl, nc))| (l.max(from)..nl.saturating_add(1).min(end)).map(move |line| (line, if line == l { c } else { 0 }, if line == nl { nc } else { usize::MAX })));
    for (line, lo, hi) in parts {
        let was = reach[line - from].get_or_insert((lo, hi));
        *was = (was.0.min(lo), was.1.max(hi));
    }
    reach.iter().zip(lines).map(|(reach, line)| reach.map_or((0, Vec::new()), |(lo, hi)| (lo, line.chars().skip(lo).take(hi.saturating_sub(lo)).collect()))).collect()
}

impl RowSpan {
    /// The source text of the row.
    pub fn text(&self) -> String {
        let s: String = self.chars.iter().map(|(_, ch)| *ch).collect();
        format!("{}{}", " ".repeat(self.indent), s.trim_end())
    }

    /// The column of a source position on the row.
    pub fn x_of(&self, pos: (usize, usize)) -> usize {
        self.indent + self.chars.iter().take_while(|(p, _)| *p < pos).map(|(_, ch)| crate::text::editor::char_width(*ch)).sum::<usize>()
    }

    /// The source position at a column: the char there, or the last place on the row.
    fn at_x(&self, x: usize) -> (usize, usize) {
        let mut w = self.indent;
        for (p, ch) in &self.chars {
            let cw = crate::text::editor::char_width(*ch);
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

/// The span with the cursor: the last one that starts at or before it.
pub fn cursor_span(spans: &[RowSpan], pos: (usize, usize)) -> Option<usize> {
    spans.iter().rposition(|s| s.chars.first().map_or(s.end, |c| c.0) <= pos).or((!spans.is_empty()).then_some(0))
}

/// Up or down by `delta` rows on the screen, for a key or the wheel: the rows that the move reaches
/// are current first (DOC-25); the move reads the spans of the screens around the view, not a wrap
/// of the whole text (BUDGET-1).
pub(crate) fn move_rows(app: &mut App, cmds: &mut Commands, delta: isize) {
    crate::core::app::fit::reach(app, cmds, delta);
    write_vertical(app, cmds, delta);
}

/// Up or down by rows on the screen, as write mode shows them; the editor's own rows when the
/// screen has none yet.
fn write_vertical(app: &mut App, cmds: &mut Commands, delta: isize) {
    use crate::core::editor::Msg as Edit;
    let plan = crate::core::app::fit::written(app, Pass::Front);
    let (spans, width) = (&plan.shown.spans, usize::from(plan.col.width));
    let e = app.docs.writer().editor();
    let msg = match cursor_span(spans, (e.row, e.col)) {
        None => Edit::Vertical { delta, width },
        Some(k) => {
            let want_x = e.want_x.unwrap_or_else(|| spans[k].x_of((e.row, e.col)));
            let target = (k as isize + delta).clamp(0, spans.len() as isize - 1) as usize;
            let (row, col) = spans[target].at_x(want_x);
            Edit::Place { row, col, want_x }
        }
    };
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(msg));
}



#[cfg(test)]
#[path = "write_rows_tests.rs"]
mod tests;
