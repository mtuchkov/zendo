//! Write mode: each row on the screen as a span of the source. A row of a joined paragraph can hold
//! the end of one source line and the start of the next; the row with the cursor shows its span as
//! source, so the wrap of the paragraph stays as in read mode.
use super::{App, Commands, Pass};
use crate::core::app::{files_apply, fit};
use crate::core::docs;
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

/// The spans of the rows that have a start: from the start of each row to the start of the next
/// one, but never into a line that starts on a later row (a hidden line, the next block). `lines`
/// are the source lines from the line `from` on, and `line_rows` the row of each of them: the
/// spans of a window of rows read only its lines.
pub fn spans(
    lines: &[String],
    from: usize,
    starts: &[(usize, (usize, usize), usize)],
    line_rows: &[usize],
) -> Vec<RowSpan> {
    // The chars of each line once, not for each row or char of it (BUDGET-1).
    let line_chars: Vec<Vec<char>> = lines.iter().map(|line| line.chars().collect()).collect();
    let end = from + lines.len();
    starts
        .iter()
        .enumerate()
        .map(|(k, &(row, start, indent))| {
            let next = starts.get(k + 1).map_or((end, 0), |s| s.1);
            let (mut chars, (mut l, mut c)) = (Vec::new(), start);
            while (l, c) < next && (from..end).contains(&l) {
                let line = &line_chars[l - from];
                if c < line.len() {
                    chars.push(((l, c), line[c]));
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
    pub(crate) fn char_at(&self, x: usize) -> Option<(usize, usize)> {
        let mut w = self.indent;
        let at = self.chars.iter().find(|(_, ch)| {
            w += editor::char_width(*ch);
            w > x
        });
        at.filter(|(_, ch)| !ch.is_whitespace() && x >= self.indent)
            .map(|(p, _)| *p)
    }

    /// The source position at a column: the char there, or the last place on the row.
    pub(crate) fn at_x(&self, x: usize) -> (usize, usize) {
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

/// The span with the cursor: the last one that starts at or before it.
pub fn cursor_span(spans: &[RowSpan], pos: (usize, usize)) -> Option<usize> {
    spans
        .iter()
        .rposition(|s| s.chars.first().map_or(s.end, |c| c.0) <= pos)
        .or((!spans.is_empty()).then_some(0))
}

/// Up or down by rows on the screen, as write mode shows them; the editor's own rows when the
/// screen has none yet.
pub(crate) fn write_vertical(app: &mut App, cmds: &mut Commands, delta: isize) {
    use crate::core::editor::Msg as Edit;
    let plan = fit::written(app, Pass::Front);
    let (spans, width) = (&plan.shown.spans, usize::from(plan.col.width));
    let cursor = app.docs.edit_cursor();
    let msg = match cursor_span(spans, cursor) {
        None => Edit::Vertical { delta, width },
        Some(k) => {
            let want_x = app
                .docs
                .edit_want_x()
                .unwrap_or_else(|| spans[k].x_of(cursor));
            let target = (k as isize + delta).clamp(0, spans.len() as isize - 1) as usize;
            let (row, col) = spans[target].at_x(want_x);
            Edit::Place { row, col, want_x }
        }
    };
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(msg));
}

#[cfg(test)]
#[path = "write_rows_tests.rs"]
mod tests;
