//! The rows of write mode of the note pane from the blocks of the model (DOC-10, DOC-17, DOC-26,
//! BUDGET-1): only the blocks of the window, the screen with a margin of a screen above it and
//! below it, are shown; the rows of a current block, which the model keeps with their inks, get
//! the colors of the theme (MODEL-7, VIEW-4); the block of the cursor line renders live with that
//! line as source, through the store of blocks, and the rows after it move by the rows that it
//! gains or loses. A block that is not current shows its rows of the model as plain text. The
//! words come from the sums of the blocks. In a code file a block is a line, with the kinds of its
//! code (DOC-8, DOC-16), and a wrapped row starts with no indent.
use super::*;
use crate::text::markdown::{BlockState, BlockStore, BlockView, Kept, Parse, Rendered};
use std::ops::Range;
use std::rc::Rc;

/// What a window of write mode is made of.
pub(crate) struct WindowOf<'a> {
    /// The blocks of the text of the editor, at the width of the column.
    pub kept: &'a Kept,
    /// The source line of the cursor, and the one of the title, which shows in the head.
    pub cursor: usize,
    pub title: Option<usize>,
    /// The rows of the head above the text, the scroll and the height of the screen.
    pub head: usize,
    pub scroll: usize,
    pub height: usize,
    pub width: usize,
    pub word_limit: usize,
}

/// The rows of a window of write mode.
#[derive(Default)]
pub(crate) struct Window {
    /// The row of the view of the first row of `body`, and the rows of the view in all.
    pub first: usize,
    pub body: Vec<Line<'static>>,
    pub total: usize,
    /// The first source line of the window, and the row of the view of each of its lines.
    pub line0: usize,
    pub line_rows: Vec<usize>,
    /// The rows that start in the source: the row of the view, the start, and the indent.
    pub starts: Vec<(usize, (usize, usize), usize)>,
    /// The words of the text, and the row of the word after the limit.
    pub words: usize,
    pub over_limit: Option<usize>,
}

/// The part of the model that renders live: the block of the cursor line, or that line alone in a
/// block that is not rendered; with its place in the model and its live render.
struct Live {
    line: usize,
    row: usize,
    rows: usize,
    words_before: usize,
    words: usize,
    block: Rc<(Rendered, Parse)>,
}

impl Live {
    /// The live part of the block `v` of the cursor line.
    fn of(v: &BlockView, w: &WindowOf, store: &mut BlockStore, t: &Theme) -> Live {
        let k = w.cursor - v.line;
        let (line, row, rows, words_before, words, src) = match v.state {
            BlockState::Raw => (w.cursor, v.row + k, 1, v.words_before + v.row_words[..k].iter().sum::<usize>(), v.row_words[k], &v.src[k..=k]),
            _ => (v.line, v.row, v.rows, v.words_before, v.words, v.src),
        };
        let raw = (w.title != Some(w.cursor)).then_some(w.cursor - line);
        let block = store.block(src, v.at, raw, w.width, t);
        Live { line, row, rows, words_before, words, block }
    }

    /// The rows that the live render gains against the model, negative when it loses some.
    fn gain(&self) -> isize {
        self.block.0.lines.len() as isize - self.rows as isize
    }

    /// The row of the view of the row `row` of the model, of the source line `line`, outside the
    /// live part: the rows after it move by its gain.
    fn view_row(&self, head: usize, row: usize, line: usize) -> usize {
        let shift = if line < self.line { 0 } else { self.gain() };
        (head + row).saturating_add_signed(shift)
    }
}

/// A run of the rows of one block in the window: the live part, the rows of a rendered block, or
/// the rows `from..to` of the model as plain text (a block that is not current, or the lines of a
/// block that is not rendered, a row each).
#[derive(Clone, Copy)]
enum Part {
    Live,
    Styled,
    Plain(usize, usize),
}

impl Part {
    /// The row of the view and the source line where the part of the block `v` starts.
    fn start(self, v: &BlockView, live: &Live, head: usize) -> (usize, usize) {
        match self {
            Part::Live => (head + live.row, live.line),
            Part::Styled => (live.view_row(head, v.row, v.line), v.line),
            Part::Plain(from, _) => (live.view_row(head, v.row + from, v.line + from), v.line + from),
        }
    }
}

/// The parts of the block `v` in the rows `model` of the model.
fn parts(v: &BlockView, cursor: bool, live: &Live, model: &Range<usize>) -> Vec<Part> {
    let clip = |from: usize, to: usize| (from.max(model.start.saturating_sub(v.row)), to.min(model.end.saturating_sub(v.row)));
    let plain = |(from, to): (usize, usize)| (from < to).then_some(Part::Plain(from, to));
    match (v.state, cursor) {
        (BlockState::Raw, true) => {
            let k = live.line - v.line;
            plain(clip(0, k)).into_iter().chain([Part::Live]).chain(plain(clip(k + 1, v.lines))).collect()
        }
        (_, true) => vec![Part::Live],
        (BlockState::Current, false) => vec![Part::Styled],
        (BlockState::Stale, false) => vec![Part::Plain(0, v.rows)],
        (BlockState::Raw, false) => plain(clip(0, v.lines)).into_iter().collect(),
    }
}

/// The rows of write mode of the window, none when the model has no block of the cursor line.
pub(crate) fn window(w: &WindowOf, store: &mut BlockStore, t: &Theme) -> Option<Window> {
    let kept = w.kept;
    let bc = kept.block_of_line(w.cursor)?;
    let live = Live::of(&kept.view(bc)?, w, store, t);
    let model = model_rows(w, &live);
    let found = kept.blocks_in(model.clone());
    let blocks = if model.start == 0 { 0 } else { found.start.min(bc) }..found.end.max(bc + 1);
    let (rows, words) = kept.totals();
    let mut out = Window { total: (w.head + rows).saturating_add_signed(live.gain()), ..Window::default() };
    let (mut started, code) = (false, kept.is_code());
    for (i, v) in blocks.filter_map(|i| Some((i, kept.view(i)?))) {
        for part in parts(&v, i == bc, &live, &model) {
            if !std::mem::replace(&mut started, true) {
                (out.first, out.line0) = part.start(&v, &live, w.head);
            }
            match part {
                Part::Live => push_rendered(&mut out, (&live.block.0.rows, &live.block.0.starts, live.block.0.lines.clone()), live.line, code),
                Part::Styled => push_rendered(&mut out, (v.line_rows, v.starts, super::super::ink::lines(v.text, t)), v.line, code),
                Part::Plain(from, to) => push_plain(&mut out, &v, (from, to), t, code),
            }
        }
    }
    let live_words: usize = live.block.0.words.iter().sum();
    out.words = (words + live_words).saturating_sub(live.words);
    out.over_limit = over_limit_row(w, &live, live_words);
    Some(out)
}

/// The rows of the model in the window: the screen and a screen above and below it, with the live
/// part; the cursor far from the screen (before the view follows it), the rows around it.
fn model_rows(w: &WindowOf, live: &Live) -> Range<usize> {
    let h = w.height.max(1);
    let top = w.head + live.row;
    let bottom = top + live.block.0.lines.len().max(1);
    let near = w.scroll.saturating_sub(h)..w.scroll + 2 * h;
    let (a, b) = if top < near.end && bottom > near.start { (near.start.min(top), near.end.max(bottom)) } else { (top.saturating_sub(h), bottom + h) };
    let end = (b - w.head.min(b)).saturating_add_signed(-live.gain()).max(live.row + live.rows);
    a.saturating_sub(w.head)..end
}

/// The spaces at the start of a row; none in a code file, whose spaces are its text.
fn indent_of(line: &Line, code: bool) -> usize {
    if code {
        return 0;
    }
    line.spans.iter().flat_map(|s| s.content.chars()).take_while(|c| *c == ' ').count()
}

/// The rows of a block: the row of each of its source lines, the start of each row in the source,
/// and its rows in the colors of the theme.
type BlockRows<'a> = (&'a [usize], &'a [Option<(usize, usize)>], Vec<Line<'static>>);

/// The rows of a block from the source line `line` at the end of the window.
fn push_rendered(out: &mut Window, (rows, starts, lines): BlockRows, line: usize, code: bool) {
    let row0 = out.first + out.body.len();
    out.line_rows.extend(rows.iter().map(|row| row0 + row));
    for (k, start) in starts.iter().enumerate() {
        let Some((l, c)) = *start else { continue };
        let indent = if c > 0 { indent_of(&lines[k], code) } else { 0 };
        out.starts.push((row0 + k, (line + l, c), indent));
    }
    out.body.extend(lines);
}

/// The rows `from..to` of the block `v` of the model as plain text: the whole block, or the lines
/// of a block that is not rendered, a row each.
fn push_plain(out: &mut Window, v: &BlockView, (from, to): (usize, usize), t: &Theme, code: bool) {
    let row0 = out.first + out.body.len();
    let lines = if v.state == BlockState::Raw { from..to } else { 0..v.lines };
    out.line_rows.extend(lines.map(|l| (row0 + v.line_rows[l]).saturating_sub(from)));
    let rows: Vec<Line<'static>> = v.text[from..to].iter().map(|row| Line::styled(row.text.clone(), Style::new().fg(t.fg))).collect();
    for (k, start) in v.starts[from..to].iter().enumerate() {
        let Some((l, c)) = *start else { continue };
        let indent = if c > 0 { indent_of(&rows[k], code) } else { 0 };
        out.starts.push((row0 + k, (v.line + l, c), indent));
    }
    out.body.extend(rows);
}

/// The row of the view of the word after the limit, from the words of the blocks of the model and
/// of the live part (as `over_limit` of the words of all rows).
fn over_limit_row(w: &WindowOf, live: &Live, live_words: usize) -> Option<usize> {
    let limit = w.word_limit;
    if limit == 0 {
        return None;
    }
    if live.words_before > limit {
        return model_word_row(w, live, limit);
    }
    if live.words_before + live_words > limit {
        let mut sum = live.words_before;
        let k = live.block.0.words.iter().position(|n| {
            sum += n;
            sum > limit
        })?;
        return Some(w.head + live.row + k);
    }
    // After the live part, the words of the model count for the words that it holds.
    model_word_row(w, live, limit + live.words - live_words)
}

/// The row of the view of the word after the first `limit` words of the model, outside the live
/// part. A block that is not current counts the words of its source, which its rows do not have:
/// its first row, below the screen and half of the margin (DOC-25).
fn model_word_row(w: &WindowOf, live: &Live, limit: usize) -> Option<usize> {
    let v = w.kept.view(w.kept.block_of_word(limit)?)?;
    if v.state != BlockState::Current {
        return Some(live.view_row(w.head, v.row, v.line));
    }
    let mut sum = v.words_before;
    let k = v.row_words.iter().position(|n| {
        sum += n;
        sum > limit
    })?;
    let line = if v.state == BlockState::Raw { v.line + k } else { v.line };
    Some(live.view_row(w.head, v.row + k, line))
}

#[cfg(test)]
#[path = "write_window_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "window_ink_tests.rs"]
mod ink_tests;
