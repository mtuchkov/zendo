//! The rows of a window of a document of blocks under its head, as the screen draws them (DOC-10,
//! DOC-17, DOC-26, BUDGET-1): only the rows of the window, the screen with a margin of a screen
//! above it and below it, are copied, and the rows of each current block of the window, which the
//! model keeps with their inks, get the colors of the theme (MODEL-7, VIEW-4), and their code the
//! kinds that the cache of the view has, else none (DOC-3, DOC-6). A block that is not current shows
//! its rows as plain text. A drawing function of the blocks, with no model and no decision: the read
//! view of the editor and the preview of the find panel draw with it.
use super::ink;
use super::theme::Theme;
use crate::text::decor::{Decor, Lit};
use crate::text::markdown::{BlockState, BlockView, Kept};
use ratatui_core::style::Style;
use ratatui_core::text::Line;
use std::ops::Range;

/// What a window of rows is made of.
pub struct RowsOf<'a> {
    /// The blocks of the text at the width of the column, and the rows of the head above them.
    pub kept: &'a Kept,
    pub head: &'a [Line<'static>],
    pub scroll: usize,
    pub height: usize,
    /// The cache of the view with the highlight of code (DOC-3).
    pub decor: &'a Decor,
}

/// The rows of a window.
#[derive(Default)]
pub struct Rows {
    /// The row of the view of the first row of `lines`, and the rows of the view in all.
    pub first: usize,
    pub total: usize,
    /// The rows of the window, styled and as plain text.
    pub lines: Vec<Line<'static>>,
    pub text: Vec<String>,
}

/// A row as plain text.
pub fn plain_of(line: &Line) -> String {
    line.spans.iter().map(|s| s.content.as_ref()).collect()
}

/// The rows of the view in the window of `scroll` and `height`, in a view of `total` rows.
pub fn window_rows(scroll: usize, height: usize, total: usize) -> Range<usize> {
    let h = height.max(1);
    scroll.saturating_sub(h).min(total)..(scroll + 2 * h).min(total)
}

/// The rows of the window of `of`, from the head and the blocks.
pub fn rows_in(of: &RowsOf, t: &Theme) -> Rows {
    let (kept, head) = (of.kept, of.head.len());
    let total = head + kept.totals().0;
    let view = window_rows(of.scroll, of.height, total);
    let mut out = Rows {
        first: view.start,
        total,
        ..Rows::default()
    };
    for line in &of.head[view.start.min(head)..view.end.min(head)] {
        out.text.push(plain_of(line));
        out.lines.push(line.clone());
    }
    let body = view.start.saturating_sub(head)..view.end.saturating_sub(head);
    let lit = (!of.decor.is_empty()).then(|| Lit::of(kept, of.decor, body.clone()));
    for v in kept.blocks_in(body.clone()).filter_map(|i| kept.view(i)) {
        let part = part_of(&v, &body);
        if !part.is_empty() {
            push_rows(&mut out, &v, part, (t, lit.as_ref()));
        }
    }
    out
}

/// The rows of the block `v` in the rows `body` of the model, in the block.
pub fn part_of(v: &BlockView, body: &Range<usize>) -> Range<usize> {
    body.start.max(v.row) - v.row..body.end.min(v.row + v.rows).saturating_sub(v.row)
}

/// The rows `part` of the block `v`: the rows of its annotations (DOC-19), then the rows of the
/// model in the colors of the theme when the block is current, with the highlight of code that
/// the cache has (DOC-3, DOC-6), else as plain text (DOC-17).
fn push_rows(out: &mut Rows, v: &BlockView, part: Range<usize>, (t, lit): (&Theme, Option<&Lit>)) {
    let notes: Vec<_> = v
        .note_rows()
        .skip(part.start)
        .take(part.end.min(v.above).saturating_sub(part.start))
        .cloned()
        .collect();
    out.lines.extend(ink::lines(&notes, t));
    out.text.extend(notes.into_iter().map(|row| row.text));
    let part = part.start.max(v.above) - v.above..part.end.max(v.above) - v.above;
    let v = &BlockView {
        notes: &[],
        above: 0,
        ..*v
    };
    match v.state {
        BlockState::Current => match lit {
            Some(lit) => out.lines.extend(ink::lines(
                &lit.rows((v.text, v.starts, v.code), part.clone(), (v.line, v.src)),
                t,
            )),
            None => out.lines.extend(ink::lines(&v.text[part.clone()], t)),
        },
        _ => out.lines.extend(
            v.row_texts(part.clone())
                .map(|text| Line::styled(text.to_string(), Style::new().fg(t.fg))),
        ),
    }
    out.text.extend(v.row_texts(part).map(str::to_string));
}
