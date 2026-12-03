//! The rows of read mode of the note pane from the blocks of the model (DOC-2, DOC-10, DOC-17,
//! DOC-26, BUDGET-1): only the rows of the window, the screen with a margin of a screen above it
//! and below it, are copied, and only the blocks of the window are styled, each through the store
//! of blocks from the state of the parse at its start. A block that is not current shows its rows
//! of the model as plain text. The words come from the sums of the blocks. In a code file a block
//! is a line, styled from the state of the highlight at its start (DOC-8, DOC-16).
use super::*;
use crate::text::markdown::{BlockState, BlockStore, BlockView, Kept};
use std::ops::Range;

/// The rows of a window of read mode.
#[derive(Default)]
pub struct ReadShown {
    /// The rows of the head as plain text: the spec button looks for the date in them.
    pub head: Vec<String>,
    /// The row of the view of the first row of `lines`, and the rows of the view in all.
    pub first: usize,
    pub total: usize,
    /// The rows of the window, styled and as plain text.
    pub lines: Vec<Line<'static>>,
    pub text: Vec<String>,
    /// The first source line of the window, the row of the view of each source line from it, and
    /// the row after the last of them.
    pub line0: usize,
    pub line_rows: Vec<usize>,
    pub end: usize,
    /// The words of the text, and the row of the word after the limit.
    pub words: usize,
    pub over_limit: Option<usize>,
}

impl ReadShown {
    /// The row `row` of the view as plain text; empty outside the head and the window.
    pub fn text_of(&self, row: usize) -> &str {
        let found = self.head.get(row).or_else(|| row.checked_sub(self.first).and_then(|k| self.text.get(k)));
        found.map_or("", String::as_str)
    }

    /// The rows of the window.
    pub fn rows(&self) -> Range<usize> {
        self.first..self.first + self.lines.len()
    }
}

/// What a window of read mode is made of.
pub(crate) struct ReadOf<'a> {
    /// The blocks of the text at the width of the column, and the rows of the head above them.
    pub kept: &'a Kept,
    pub head: &'a [Line<'static>],
    pub scroll: usize,
    pub height: usize,
    pub width: usize,
    pub word_limit: usize,
}

/// A row as plain text.
pub(crate) fn plain_of(line: &Line) -> String {
    line.spans.iter().map(|s| s.content.as_ref()).collect()
}

/// The rows of the view in the window of `scroll` and `height`, in a view of `total` rows.
fn window_rows(scroll: usize, height: usize, total: usize) -> Range<usize> {
    let h = height.max(1);
    scroll.saturating_sub(h).min(total)..(scroll + 2 * h).min(total)
}

/// The rows of read mode of the window, from the blocks of the model.
pub(crate) fn window(of: &ReadOf, store: &mut BlockStore, t: &Theme) -> ReadShown {
    let (kept, head) = (of.kept, of.head.len());
    let (rows, words) = kept.totals();
    let view = window_rows(of.scroll, of.height, head + rows);
    let over_limit = over_limit_row(kept, head, of.word_limit);
    let mut out = ReadShown { head: of.head.iter().map(plain_of).collect(), first: view.start, total: head + rows, words, over_limit, ..ReadShown::default() };
    for line in &of.head[view.start.min(head)..view.end.min(head)] {
        out.text.push(plain_of(line));
        out.lines.push(line.clone());
    }
    let body = view.start.saturating_sub(head)..view.end.saturating_sub(head);
    let blocks = kept.blocks_in(body.clone());
    // The block before the window too: a source line at its end can have its row in the window.
    let lines = blocks.start.saturating_sub(1)..blocks.end;
    out.line0 = kept.view(lines.start).map_or(0, |v| v.line);
    out.end = head + kept.view(lines.end).map_or(rows, |v| v.row);
    for v in lines.filter_map(|i| kept.view(i)) {
        out.line_rows.extend(v.line_rows.iter().map(|r| head + v.row + r));
        let part = part_of(&v, &body);
        if !part.is_empty() {
            push_rows(&mut out, &v, part, (store, of.width, t));
        }
    }
    out
}

/// The rows of the block `v` in the rows `body` of the model, in the block.
fn part_of(v: &BlockView, body: &Range<usize>) -> Range<usize> {
    body.start.max(v.row) - v.row..body.end.min(v.row + v.rows).saturating_sub(v.row)
}

/// The rows `rows` of the view as plain text, from the head `head` and the blocks of the model,
/// with no style: the selection in a table looks for its table in them (PANES-35).
pub(crate) fn model_text(head: &[String], kept: &Kept, rows: Range<usize>) -> Vec<String> {
    let end = rows.end.min(head.len() + kept.totals().0);
    let rows = rows.start.min(end)..end;
    let body = rows.start.saturating_sub(head.len())..rows.end.saturating_sub(head.len());
    let mut out = head.get(rows.start..rows.end.min(head.len())).unwrap_or_default().to_vec();
    for v in kept.blocks_in(body.clone()).filter_map(|i| kept.view(i)) {
        out.extend(v.text.get(part_of(&v, &body)).unwrap_or_default().iter().cloned());
    }
    out
}

/// The rows `part` of the block `v`: styled from the store when the block is current, else its
/// rows of the model as plain text (DOC-17).
fn push_rows(out: &mut ReadShown, v: &BlockView, part: Range<usize>, (store, width, t): (&mut BlockStore, usize, &Theme)) {
    let styled = (v.state == BlockState::Current).then(|| store.block(v.src, v.at, None, width, t));
    let rows = styled.as_ref().map(|b| &b.0.lines).filter(|lines| lines.len() == v.rows);
    match rows {
        Some(lines) => out.lines.extend(lines[part.clone()].iter().cloned()),
        None => out.lines.extend(v.text[part.clone()].iter().map(|s| Line::styled(s.clone(), Style::new().fg(t.fg)))),
    }
    out.text.extend(v.text[part].iter().cloned());
}

/// The row of the view of the word after the first `limit` words, from the words of the blocks.
fn over_limit_row(kept: &Kept, head: usize, limit: usize) -> Option<usize> {
    if limit == 0 {
        return None;
    }
    let v = kept.view(kept.block_of_word(limit)?)?;
    let mut sum = v.words_before;
    let k = v.row_words.iter().position(|n| {
        sum += n;
        sum > limit
    })?;
    Some(head + v.row + k)
}

/// The row of the view of the source line and char `at`, through the block of its line; a line
/// after the text is its last line.
pub(crate) fn say_row(kept: &Kept, head: usize, (line, col): (usize, usize)) -> usize {
    let Some(v) = kept.block_of_line(line).or(kept.block_count().checked_sub(1)).and_then(|i| kept.view(i)) else { return 0 };
    let src: Vec<&str> = v.src.iter().map(|(l, _)| l.as_str()).collect();
    let (row, _) = crate::core::app::cursor_map::source_to_shown_in(v.text, v.line_rows, v.code, &src, (line - v.line, col));
    head + v.row + row
}

/// The window of read mode cut from the rows of the whole note `all`: a note whose rows the model
/// does not hold.
pub(crate) fn cut(all: &ReadRows, scroll: usize, height: usize, word_limit: usize) -> ReadShown {
    let view = window_rows(scroll, height, all.lines.len());
    // From the first line of the row at the top of the window.
    let top = all.rows.partition_point(|r| *r <= view.start).checked_sub(1).map_or(0, |k| all.rows.partition_point(|r| *r < all.rows[k]));
    let bottom = all.rows.partition_point(|r| *r < view.end);
    let head = all.rows.first().map_or(all.text.len(), |row| (*row).min(all.text.len()));
    ReadShown {
        head: all.text[..head].to_vec(),
        first: view.start,
        total: all.lines.len(),
        lines: all.lines[view.clone()].to_vec(),
        text: all.text[view].to_vec(),
        line0: top,
        line_rows: all.rows[top..bottom].to_vec(),
        end: all.rows.get(bottom).copied().unwrap_or(all.lines.len()),
        words: all.words.iter().sum(),
        over_limit: over_limit(&all.words, word_limit),
    }
}

#[cfg(test)]
#[path = "read_window_tests.rs"]
pub(super) mod tests;
