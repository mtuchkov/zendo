//! The cursor stays on the same char when the mode changes: the read cursor is a row and a char of
//! the formatted text, the write cursor a line and a char of the source.
//!
//! Where the map lives (#290): the root keeps it, and asks the editor only for plain facts, the
//! read cursor, the cursor and the lines of write mode (`Docs::read_cursor`, `edit_cursor`,
//! `edit_lines`). The map needs more than the state of the editor and the layout: the rows that it
//! maps are the ones of the key that the root makes from the theme, the head of the note and the
//! width (`ui::read_geometry`); the source is the text of the library while no editor holds the
//! note (`ui::doc_lines`); and the same map serves rows that the editor does not hold, the
//! transcript of the chat (`shown_text`) and the window of read mode (`ui::read_window`). The
//! decision goes to the editor as its message (`editor::Msg::Cursor`, `read::Msg::Place`).
use super::{App, Commands, Pass};
use crate::text::align::{align, joined_source, joined_view, split, to_shown, to_source};

use crate::core::app::{files_apply, fit, info};
use crate::core::editor::{Flags, LineRows, Texts, read};
use crate::core::{docs, editor, ui};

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

/// The source line and char under a cursor of the formatted text.
pub fn shown_to_source<T: Texts + ?Sized, R: LineRows + ?Sized, S: AsRef<str>>(
    shown: &T,
    rows: &R,
    src: &[S],
    at: (usize, usize),
) -> (usize, usize) {
    shown_to_source_in(shown, rows, (&[][..], &[][..]), src, at)
}

/// `shown_to_source` with whether each row is code and whether it is a row of an annotation: the
/// decoration of a row of prose is no text, the spaces and bars of a row of code are (NOTE-28);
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

/// The formatted row and char of a source line and char.
pub fn source_to_shown<T: Texts + ?Sized, R: LineRows + ?Sized, S: AsRef<str>>(
    shown: &T,
    rows: &R,
    src: &[S],
    at: (usize, usize),
) -> (usize, usize) {
    source_to_shown_in(shown, rows, (&[][..], &[][..]), src, at)
}

/// `source_to_shown` with whether each row is code and whether it is a row of an annotation.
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

/// The source line and char, from 0, of the read cursor of the document that shows, in its text
/// as read mode shows it; none when no document shows.
pub fn read_cursor(app: &App) -> Option<(usize, usize)> {
    let note = info::note_facts(app)?;
    let src = ui::doc_lines(app, Pass::Front, &note);
    let shown = fit::shown(app, Pass::Front);
    let cursor = app.docs.read_cursor();
    Some(shown_to_source_in(
        &shown.text,
        &shown.rows,
        (&shown.code, &shown.note),
        &src[..],
        cursor,
    ))
}

/// Read → write: the editor cursor on the char of the read cursor.
/// The lines of the editor are read in place: no copy of the note (BUDGET-1).
pub(crate) fn cursor_to_editor(app: &mut App, cmds: &mut Commands) {
    let shown = fit::shown(app, Pass::Front);
    let src = app.docs.edit_lines();
    let (line, col) = shown_to_source_in(
        &shown.text,
        &shown.rows,
        (&shown.code, &shown.note),
        src,
        app.docs.read_cursor(),
    );
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Editor(editor::Msg::Cursor { row: line, col }),
    );
}

/// Write → read: the read cursor on the char of the editor cursor, in the text as it is now.
pub(crate) fn cursor_to_read(app: &mut App, cmds: &mut Commands) {
    let shown = fit::read_model(app, cmds);
    let Some(note) = info::note_facts(app) else {
        return;
    };
    let src = ui::doc_lines(app, Pass::Front, &note);
    let (row, col) = source_to_shown_in(
        &shown.text,
        &shown.rows,
        (&shown.code, &shown.note),
        &src[..],
        app.docs.edit_cursor(),
    );
    files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::Place { row, col }));
}

#[cfg(test)]
#[path = "cursor_map_tests.rs"]
mod tests;
