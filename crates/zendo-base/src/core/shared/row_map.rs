//! The map between the rows of a read view and the source lines (NOTE-28): the read cursor is a row
//! and a char of the formatted text, the write cursor a line and a char of the source. The map takes
//! plain rows: the ones of the document of an editor, a block of them, or the rows of another view,
//! the transcript of the chat (#290). It holds no model and decides nothing: the editors of the
//! documents and the root read with it.
use super::row_lines::{Flags, LineRows, Texts};
use crate::text::align::{align, joined_source, joined_view, split, to_shown, to_source};
use crate::text::markdown::Kept;

/// The rows of the first `n` source lines, of the rows of a view, of their marks.
type View<'a, T, R, F, G> = (&'a T, (&'a R, usize), (&'a F, &'a G));

/// The rendered rows of the source line `line` of the first `n` lines, and the source lines that
/// share them (a joined paragraph): `(first row, end row, first line, last line)`. The rows of the
/// annotations of the next line are not its rows (`note`, DOC-19).
fn group<R: LineRows + ?Sized, G: Flags + ?Sized>(
    (rows, n): (&R, usize),
    (total, note): (usize, &G),
    line: usize,
) -> (usize, usize, usize, usize) {
    let at = |k: usize| rows.row(k).filter(|_| k < n);
    let v = at(line).unwrap_or(0);
    let first = (0..=line)
        .rev()
        .take_while(|k| at(*k) == Some(v))
        .last()
        .unwrap_or(line);
    let last = (line..n)
        .take_while(|k| at(*k) == Some(v))
        .last()
        .unwrap_or(line);
    let next = at(last + 1).unwrap_or(total);
    let end = (v + 1..next)
        .rev()
        .find(|r| note.flag(*r) != Some(true))
        .map_or(v + 1, |r| r + 1);
    (v, end, first, last)
}

/// A source line that read mode does not show: a blank, the title, a line of only tags.
fn unseen<S: AsRef<str>>(src: &[S], k: usize) -> bool {
    let t = src[k].as_ref().trim();
    t.is_empty()
        || (k == 0 && t.starts_with("# "))
        || t.split_whitespace()
            .all(|w| w.len() > 1 && w.starts_with('#') && !w.starts_with("##"))
}

/// The source lines of a group without the ones read mode does not show at its start.
fn seen<S: AsRef<str>>(src: &[S], first: usize, last: usize) -> usize {
    (first..=last).find(|k| !unseen(src, *k)).unwrap_or(first)
}

/// The source line and char, in the lines `src`, of the place `(row, col)` of the rows `shown`,
/// whose source lines start on the rows `rows`, with whether each row is code and whether it is a
/// row of an annotation: the decoration of a row of prose is no text, the spaces and bars of a row of code are (NOTE-28);
/// an annotation is no text (DOC-19).
pub fn shown_to_source_in<T, R, F, G, S>(
    shown: &T,
    rows: &R,
    (code, note): (&F, &G),
    src: &[S],
    (row, col): (usize, usize),
) -> (usize, usize)
where
    T: Texts + ?Sized,
    R: LineRows + ?Sized,
    F: Flags + ?Sized,
    G: Flags + ?Sized,
    S: AsRef<str>,
{
    // A source shorter than its rows maps only the lines that it has (FAIL-1).
    let n = rows.count().min(src.len());
    // The rows of the source lines go up: a binary search finds the last line at or above the row,
    // with no look at the other lines (BUDGET-1).
    let Some(line) = rows.search(n, |r| r <= row).checked_sub(1) else {
        return (0, 0);
    };
    let (v, view, view_starts, view_skips, first, last) =
        view_of((shown, (rows, n), (code, note)), line);
    let first = seen(src, first, last);
    let (source, src_starts, skips) = joined_source(&src[first..=last]);
    // A char in the decoration of a row is the first char after it.
    let k = row.saturating_sub(v);
    let i = view_starts
        .get(k)
        .copied()
        .unwrap_or(0)
        .saturating_add(col.saturating_sub(view_skips.get(k).copied().unwrap_or(0)));
    let j = to_source(&align(&view, &source), i, source.len());
    let (k, c) = split(&src_starts, j);
    (first + k, c + skips[k])
}

/// The first row of the group of the source line `line`, its rows joined, where each starts and
/// the chars of decoration that each leaves out, and the first and the last line of the group.
#[allow(clippy::type_complexity)]
fn view_of<T, R, F, G>(
    (shown, rows, (code, note)): View<'_, T, R, F, G>,
    line: usize,
) -> (usize, Vec<char>, Vec<usize>, Vec<usize>, usize, usize)
where
    T: Texts + ?Sized,
    R: LineRows + ?Sized,
    F: Flags + ?Sized,
    G: Flags + ?Sized,
{
    let (v, end, first, last) = group(rows, (shown.count(), note), line);
    let (view, starts, skips) = joined_view(&shown.texts(v..end), !code.flag(v).unwrap_or(false));
    (v, view, starts, skips, first, last)
}

/// The row and char of the rows `shown` of the source line and char `(line, col)` of the lines
/// `src`, whose source lines start on the rows `rows`, with whether each row is code and whether it
/// is a row of an annotation.
pub fn source_to_shown_in<T, R, F, G, S>(
    shown: &T,
    rows: &R,
    (code, note): (&F, &G),
    src: &[S],
    (line, col): (usize, usize),
) -> (usize, usize)
where
    T: Texts + ?Sized,
    R: LineRows + ?Sized,
    F: Flags + ?Sized,
    G: Flags + ?Sized,
    S: AsRef<str>,
{
    let n = rows.count().min(src.len());
    if line >= n {
        return (n.checked_sub(1).and_then(|k| rows.row(k)).unwrap_or(0), 0);
    }
    let (v, view, view_starts, view_skips, first, last) =
        view_of((shown, (rows, n), (code, note)), line);
    let first = seen(src, first, last).min(line);
    let (source, src_starts, skips) = joined_source(&src[first..=last]);
    // A char past the end of its line, as a broken state can give, is the end of the line; a char
    // in the continuation markup of the line is its first char.
    let j = src_starts[line - first]
        + col
            .min(src[line].as_ref().chars().count())
            .saturating_sub(skips[line - first]);
    let i = to_shown(&align(&view, &source), j).min(view.len().saturating_sub(1));
    let (k, c) = split(&view_starts, i);
    (v + k, c + view_skips.get(k).copied().unwrap_or(0))
}

/// The row of the view of the source line and char `at`, through the block of its line in `kept`,
/// under `head` rows of the head; a line after the text is its last line.
pub fn say_row(kept: &Kept, head: usize, (line, col): (usize, usize)) -> usize {
    let Some(v) = kept
        .block_of_line(line)
        .or(kept.block_count().checked_sub(1))
        .and_then(|i| kept.view(i))
    else {
        return 0;
    };
    let src: Vec<&str> = v.src.iter().map(|(l, _)| l.as_str()).collect();
    // The rows of its text, under the rows of its annotations (DOC-19).
    let text: Vec<String> = v.row_texts(v.above..v.rows).map(str::to_string).collect();
    let (row, _) = source_to_shown_in(
        &text,
        v.line_rows,
        (v.code, &[]),
        &src,
        (line - v.line, col),
    );
    head + v.row + v.above + row
}

#[cfg(test)]
#[path = "row_map_tests.rs"]
mod tests;
