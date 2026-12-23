//! The rows of write mode of the note pane and of the float from the blocks of the model (DOC-10,
//! DOC-17, DOC-26, BUDGET-1): only the blocks of the window, the screen with a margin of a screen
//! above it and below it, are shown; the rows of a current block, which the model keeps with their
//! inks, get the colors of the theme (MODEL-7, VIEW-4), and their code the kinds that the cache of
//! the view has, else none (DOC-3, DOC-6). The block of the cursor line, which the
//! model renders live with that line as source, takes its place, and the rows after it move by the
//! rows that it gains or loses. A block that is not current shows its rows of the model as plain
//! text. The words come from the sums of the blocks. In a code file a block is a line (DOC-8), and
//! a wrapped row starts with no indent.
use crate::text::decor;
use crate::text::decor::{Decor, Lit};
use crate::text::ink::{Hue, Ink, Row, piece};
use crate::text::markdown::{BlockState, BlockView, Kept, Live};
use std::borrow::Cow;
use std::mem;
use std::ops::Range;

/// What a window of write mode is made of.
pub(super) struct WindowOf<'a> {
    /// The blocks of the text of the editor, at the width of the column, and the live block of the
    /// cursor line.
    pub kept: &'a Kept,
    pub live: &'a Live,
    /// The rows of the head above the text, the scroll and the height of the screen.
    pub head: usize,
    pub scroll: usize,
    pub height: usize,
    pub word_limit: usize,
    /// The cache of the view with the highlight of code (DOC-3).
    pub decor: &'a Decor,
}

/// The rows of a window of write mode.
#[derive(Default)]
pub(super) struct Window {
    /// The row of the view of the first row of `body`, and the rows of the view in all. The rows
    /// have no theme: the draw colors the ones that it shows (MODEL-7).
    pub first: usize,
    pub body: Vec<Row>,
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

/// The row of the view of the row `row` of the model, of the source line `line`, outside the live
/// part `live`: the rows after it move by its gain.
fn view_row(live: &Live, head: usize, row: usize, line: usize) -> usize {
    let shift = if line < live.line { 0 } else { live.gain() };
    (head + row).saturating_add_signed(shift)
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
            Part::Styled => (view_row(live, head, v.row, v.line), v.line),
            Part::Plain(from, _) => (
                view_row(live, head, v.row + from, v.line + from),
                v.line + from,
            ),
        }
    }
}

/// The parts of the block `v` in the rows `model` of the model.
fn parts(v: &BlockView, cursor: bool, live: &Live, model: &Range<usize>) -> Vec<Part> {
    let clip = |from: usize, to: usize| {
        (
            from.max(model.start.saturating_sub(v.row)),
            to.min(model.end.saturating_sub(v.row)),
        )
    };
    let plain = |(from, to): (usize, usize)| (from < to).then_some(Part::Plain(from, to));
    match (v.state, cursor) {
        (BlockState::Raw, true) => {
            let k = live.line - v.line;
            plain(clip(0, k))
                .into_iter()
                .chain([Part::Live])
                .chain(plain(clip(k + 1, v.lines)))
                .collect()
        }
        (_, true) => vec![Part::Live],
        (BlockState::Current, false) => vec![Part::Styled],
        (BlockState::Stale, false) => vec![Part::Plain(0, v.rows)],
        (BlockState::Raw, false) => plain(clip(0, v.lines)).into_iter().collect(),
    }
}

/// The rows of write mode of the window, none when the model has no block of the cursor line.
pub(super) fn window(w: &WindowOf) -> Option<Window> {
    let (kept, live) = (w.kept, w.live);
    let bc = kept.block_of_line(live.cursor)?;
    let model = model_rows(w, live);
    let found = kept.blocks_in(model.clone());
    let blocks = if model.start == 0 {
        0
    } else {
        found.start.min(bc)
    }..found.end.max(bc + 1);
    let rows = kept.totals().0;
    let mut out = Window {
        total: (w.head + rows).saturating_add_signed(live.gain()),
        ..Window::default()
    };
    let (mut started, code) = (false, kept.is_code());
    let lit = (!w.decor.is_empty()).then(|| Lit::of(kept, w.decor, rows_of(kept, &blocks)));
    for (i, v) in blocks.filter_map(|i| Some((i, kept.view(i)?))) {
        for part in parts(&v, i == bc, live, &model) {
            if !mem::replace(&mut started, true) {
                (out.first, out.line0) = part.start(&v, live, w.head);
            }
            match part {
                Part::Live => push_rendered(
                    &mut out,
                    (
                        &live.block.rows,
                        &live.block.starts,
                        painted(
                            lit.as_ref(),
                            kept,
                            (&live.block.lines, &live.block.starts, &live.block.code),
                            live.line,
                        ),
                    ),
                    live.line,
                    code,
                ),
                Part::Styled => push_rendered(
                    &mut out,
                    (
                        v.line_rows,
                        v.starts,
                        painted(lit.as_ref(), kept, (v.text, v.starts, v.code), v.line),
                    ),
                    v.line,
                    code,
                ),
                Part::Plain(from, to) => push_plain(&mut out, &v, (from, to), code),
            }
        }
    }
    (out.words, out.over_limit) = words_of(kept, live, (w.head, w.word_limit));
    Some(out)
}

/// The words of the text of `kept` with the live part `live`, and the row of the view of the word
/// after the first `limit` words, under `head` rows of the head.
pub(super) fn words_of(
    kept: &Kept,
    live: &Live,
    (head, limit): (usize, usize),
) -> (usize, Option<usize>) {
    let live_words: usize = live.block.words.iter().sum();
    let words = (kept.totals().1 + live_words).saturating_sub(live.words);
    (words, over_limit_row(kept, live, (head, limit), live_words))
}

/// The rows of the model in the window: the screen and a screen above and below it, with the live
/// part; the cursor far from the screen (before the view follows it), the rows around it.
fn model_rows(w: &WindowOf, live: &Live) -> Range<usize> {
    let h = w.height.max(1);
    let top = w.head + live.row;
    let bottom = top + live.block.lines.len().max(1);
    let near = w.scroll.saturating_sub(h)..w.scroll + 2 * h;
    let (a, b) = if top < near.end && bottom > near.start {
        (near.start.min(top), near.end.max(bottom))
    } else {
        (top.saturating_sub(h), bottom + h)
    };
    let end = (b - w.head.min(b))
        .saturating_add_signed(-live.gain())
        .max(live.row + live.rows);
    a.saturating_sub(w.head)..end
}

/// The spaces at the start of a row; none in a code file, whose spaces are its text.
fn indent_of(row: &Row, code: bool) -> usize {
    if code {
        return 0;
    }
    row.text.chars().take_while(|c| *c == ' ').count()
}

/// The rows of a block of `kept` from the source line `line`, with the kinds of the cache;
/// borrowed with no cache (D25-7).
fn painted<'r>(
    lit: Option<&Lit>,
    kept: &Kept,
    (rows, starts, code): decor::BlockRows<'r>,
    line: usize,
) -> Cow<'r, [Row]> {
    match lit {
        Some(lit) => Cow::Owned(lit.rows(
            (rows, starts, code),
            0..rows.len(),
            (line, &kept.source()[line..]),
        )),
        None => Cow::Borrowed(rows),
    }
}

/// The rows of the model of the blocks `blocks`.
fn rows_of(kept: &Kept, blocks: &Range<usize>) -> Range<usize> {
    let row = |i: usize| kept.view(i).map_or(kept.totals().0, |v| v.row);
    row(blocks.start)..row(blocks.end)
}

/// The rows of a block: the row of each of its source lines, the start of each row in the source,
/// and its rows with no theme, with the highlight of code that the cache has.
type BlockRows<'a> = (&'a [usize], &'a [Option<(usize, usize)>], Cow<'a, [Row]>);

/// The rows of a block from the source line `line` at the end of the window.
fn push_rendered(out: &mut Window, (rows, starts, lines): BlockRows, line: usize, code: bool) {
    let row0 = out.first + out.body.len();
    out.line_rows.extend(rows.iter().map(|row| row0 + row));
    for (k, start) in starts.iter().enumerate() {
        let Some((l, c)) = *start else { continue };
        let indent = if c > 0 { indent_of(&lines[k], code) } else { 0 };
        out.starts.push((row0 + k, (line + l, c), indent));
    }
    match lines {
        Cow::Borrowed(rows) => out.body.extend(rows.iter().cloned()),
        Cow::Owned(rows) => out.body.extend(rows),
    }
}

/// The rows `from..to` of the block `v` of the model as plain text: the whole block, or the lines
/// of a block that is not rendered, a row each.
fn push_plain(out: &mut Window, v: &BlockView, (from, to): (usize, usize), code: bool) {
    let row0 = out.first + out.body.len();
    let lines = if v.state == BlockState::Raw {
        from..to
    } else {
        0..v.lines
    };
    out.line_rows
        .extend(lines.map(|l| (row0 + v.line_rows[l]).saturating_sub(from)));
    let rows: Vec<Row> = v
        .row_texts(from..to)
        .map(|text| Row::of(vec![piece(text, Ink::default())]).filled(Ink::of(Hue::Fg)))
        .collect();
    for (k, start) in v.starts[from..to].iter().enumerate() {
        let Some((l, c)) = *start else { continue };
        let indent = if c > 0 { indent_of(&rows[k], code) } else { 0 };
        out.starts.push((row0 + k, (v.line + l, c), indent));
    }
    out.body.extend(rows);
}

/// The row of the view of the word after the limit, from the words of the blocks of the model and
/// of the live part (as `over_limit` of the words of all rows).
fn over_limit_row(
    kept: &Kept,
    live: &Live,
    (head, limit): (usize, usize),
    live_words: usize,
) -> Option<usize> {
    if limit == 0 {
        return None;
    }
    if live.words_before > limit {
        return model_word_row(kept, live, head, limit);
    }
    if live.words_before + live_words > limit {
        let mut sum = live.words_before;
        let k = live.block.words.iter().position(|n| {
            sum += n;
            sum > limit
        })?;
        return Some(head + live.row + k);
    }
    // After the live part, the words of the model count for the words that it holds.
    model_word_row(kept, live, head, limit + live.words - live_words)
}

/// The row of the view of the word after the first `limit` words of the model, outside the live
/// part. A block that is not current counts the words of its source, which its rows do not have:
/// its first row, below the screen and half of the margin (DOC-25).
fn model_word_row(kept: &Kept, live: &Live, head: usize, limit: usize) -> Option<usize> {
    let v = kept.view(kept.block_of_word(limit)?)?;
    if v.state != BlockState::Current {
        return Some(view_row(live, head, v.row, v.line));
    }
    let mut sum = v.words_before;
    let k = v.row_words.iter().position(|n| {
        sum += n;
        sum > limit
    })?;
    let line = if v.state == BlockState::Raw {
        v.line + k
    } else {
        v.line
    };
    Some(view_row(live, head, v.row + k, line))
}

#[cfg(test)]
#[path = "view_write_window_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "view_ink_tests.rs"]
mod ink_tests;
