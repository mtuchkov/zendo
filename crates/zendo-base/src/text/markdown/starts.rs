//! Write mode: where each rendered row starts in the source, so that the row with the cursor can
//! show the source of its own words and keep the wrap of read mode.
use super::{Mark, Renderer, raw_inked};
use crate::text::align::{ToSource, align, joined_source, joined_view, split};
use crate::text::editor;

/// The starts of the rows `from..` of `out`: the render of the source lines `first..first + n`.
/// A logical line that shows nothing (a line of tags) shows its source while the cursor is on it.
pub(super) fn add(
    r: &mut Renderer,
    starts: &mut Vec<Option<(usize, usize)>>,
    from: usize,
    src: &[(String, Mark)],
    (first, n): (usize, usize),
    cursor: bool,
) {
    starts.resize(from, None);
    if r.out.len() == from && cursor {
        let line = &src[first].0;
        r.out.extend(raw_inked(line, r.width));
        starts.extend(
            editor::wrap_line(line, r.width)
                .into_iter()
                .map(|(a, _)| Some((first, a))),
        );
        return;
    }
    let cut = cut_rows(r, from);
    if !cut.is_empty() {
        starts.extend(cut.iter().map(|(_, ch)| Some((first, *ch))));
        return;
    }
    let shown: Vec<String> = r.out[from..].iter().map(|row| row.text.clone()).collect();
    let lines: Vec<&str> = src[first..first + n]
        .iter()
        .map(|(l, _)| l.as_str())
        .collect();
    starts.extend(row_starts(&shown, &lines, first).into_iter().map(Some));
}

/// The rows `from..` of a line of code or of the front matter, each with the char where the render
/// cut it: a line of code is a hard wrap, and the rows of a line of the front matter start after
/// the chars of the rows before them. The rows come in order: the ones of this line are the last
/// (BUDGET-1). None for another line.
fn cut_rows(r: &Renderer, from: usize) -> &[(usize, usize)] {
    let code = &r.code_rows[r.code_rows.partition_point(|(row, _)| *row < from)..];
    if code.is_empty() {
        &r.front_rows[r.front_rows.partition_point(|(row, _)| *row < from)..]
    } else {
        code
    }
}

/// The starts of the rows of code or of the front matter `from..` of `out`, the render of the
/// source line `first`, where the render cut it: read mode has the starts of these rows only, for
/// the paint of their kinds (DOC-3).
pub(super) fn code(
    r: &Renderer,
    starts: &mut Vec<Option<(usize, usize)>>,
    from: usize,
    first: usize,
) {
    let cut = cut_rows(r, from);
    if !cut.is_empty() {
        starts.resize(from, None);
        starts.extend(cut.iter().map(|(_, ch)| Some((first, *ch))));
    }
}

/// Where each row of one logical line starts: the first row at the start of its first line, the
/// others at the word that begins them, with the markup before the word.
fn row_starts(shown: &[String], src: &[&str], first: usize) -> Vec<(usize, usize)> {
    let (view, view_starts, _) = joined_view(shown, true);
    let (source, src_starts, skips) = joined_source(src);
    let map = align(&view, &source);
    let mut to_source = ToSource::new(&map, source.len());
    let mut prev = 0;
    view_starts
        .iter()
        .enumerate()
        .map(|(k, &i)| {
            let mut j = if k == 0 { 0 } else { to_source.at(i).max(prev) };
            // Back to the start of the word, with the markup before it, not past the row before:
            // a word longer than a row wraps in itself, and its rows start in it (BUDGET-1).
            let at = j;
            while j > prev && !source[j - 1].is_whitespace() {
                j -= 1;
            }
            // The start of a word after the row before; else the row is in the word.
            if k > 0 && !(j > prev && source[j - 1].is_whitespace()) {
                j = at;
            }
            prev = j;
            let (l, c) = split(&src_starts, j);
            (first + l, c + skips[l])
        })
        .collect()
}
