//! The window of read mode of the note pane from the blocks of the model (DOC-2, DOC-10, DOC-17,
//! DOC-26, BUDGET-1): the rows of the window, the screen with a margin of a screen above it and
//! below it, drawn by `core::shared::read_rows`, with the rows of the source lines of the window
//! and the row of the word after the limit, from the sums of the blocks. In a code file a block is
//! a line (DOC-8).
use crate::core::shared::read_rows::{RowsOf, part_of, plain_of, rows_in, window_rows};
use crate::core::shared::theme::Theme;
use crate::text::counts;
use crate::text::markdown::Kept;
use ratatui::text::Line;
use std::ops::Range;

/// The rows of a window of read mode.
#[derive(Default)]
pub(in crate::core) struct ReadShown {
    /// The rows of the head as plain text.
    pub head: Vec<String>,
    /// The row of the view of the first row of `lines`.
    pub first: usize,
    /// The rows of the window, styled and as plain text.
    pub lines: Vec<Line<'static>>,
    pub text: Vec<String>,
    /// The first source line of the window, the row of the view of each source line from it, and
    /// the row after the last of them.
    pub line0: usize,
    pub line_rows: Vec<usize>,
    pub end: usize,
}

impl ReadShown {
    /// The row `row` of the view as plain text; empty outside the head and the window.
    pub fn text_of(&self, row: usize) -> &str {
        let found = self
            .head
            .get(row)
            .or_else(|| row.checked_sub(self.first).and_then(|k| self.text.get(k)));
        found.map_or("", String::as_str)
    }

    /// The rows of the window.
    pub fn rows(&self) -> Range<usize> {
        self.first..self.first + self.lines.len()
    }
}

/// The rows of read mode of the window, from the blocks of the model.
pub(in crate::core) fn window(of: &RowsOf, t: &Theme) -> ReadShown {
    let (kept, head) = (of.kept, of.head.len());
    let rows = kept.totals().0;
    let view = window_rows(of.scroll, of.height, head + rows);
    let drawn = rows_in(of, t);
    counts::windowed(drawn.lines.len());
    let body = view.start.saturating_sub(head)..view.end.saturating_sub(head);
    let blocks = kept.blocks_in(body);
    // The block before the window too: a source line at its end can have its row in the window.
    let lines = blocks.start.saturating_sub(1)..blocks.end;
    let mut line_rows = Vec::new();
    for v in lines.clone().filter_map(|i| kept.view(i)) {
        line_rows.extend(v.line_rows.iter().map(|r| head + v.row + v.above + r));
    }
    ReadShown {
        head: of.head.iter().map(plain_of).collect(),
        first: drawn.first,
        lines: drawn.lines,
        text: drawn.text,
        line0: kept.view(lines.start).map_or(0, |v| v.line),
        line_rows,
        end: head + kept.view(lines.end).map_or(rows, |v| v.row),
    }
}

/// The rows `rows` of the view as plain text, from the head `head` and the blocks of the model,
/// with no style: the selection in a table looks for its table in them (PANES-35).
pub(in crate::core) fn model_text(head: &[String], kept: &Kept, rows: Range<usize>) -> Vec<String> {
    let end = rows.end.min(head.len() + kept.totals().0);
    let rows = rows.start.min(end)..end;
    let body = rows.start.saturating_sub(head.len())..rows.end.saturating_sub(head.len());
    let mut out = head
        .get(rows.start..rows.end.min(head.len()))
        .unwrap_or_default()
        .to_vec();
    for v in kept.blocks_in(body.clone()).filter_map(|i| kept.view(i)) {
        out.extend(v.row_texts(part_of(&v, &body)).map(str::to_string));
    }
    out
}

/// The row of the view of the word after the first `limit` words, from the words of the blocks.
pub(in crate::core) fn over_limit_row(kept: &Kept, head: usize, limit: usize) -> Option<usize> {
    if limit == 0 {
        return None;
    }
    let v = kept.view(kept.block_of_word(limit)?)?;
    let mut sum = v.words_before;
    let k = v.row_words.iter().position(|n| {
        sum += n;
        sum > limit
    })?;
    Some(head + v.row + v.above + k)
}

#[cfg(test)]
#[path = "view_window_tests.rs"]
pub(in crate::core::docs) mod tests;
