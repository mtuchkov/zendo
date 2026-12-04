//! The cursor stays on the same char when the mode changes: the read cursor is a row and a char of
//! the formatted text, the write cursor a line and a char of the source.
use super::*;
use crate::text::align::{align, joined_source, joined_view, split, to_shown, to_source};

/// The rendered rows of the source line `line`, and the source lines that share them (a joined
/// paragraph): `(first row, end row, first line, last line)`. The rows of the annotations of the
/// next line are not its rows (`note`, DOC-19).
fn group(rows: &[usize], (total, note): (usize, &[bool]), line: usize) -> (usize, usize, usize, usize) {
    let v = rows[line];
    let first = (0..=line).rev().take_while(|k| rows[*k] == v).last().unwrap_or(line);
    let last = (line..rows.len()).take_while(|k| rows[*k] == v).last().unwrap_or(line);
    let next = rows.get(last + 1).copied().unwrap_or(total);
    let end = (v + 1..next).rev().find(|r| note.get(*r) != Some(&true)).map_or(v + 1, |r| r + 1);
    (v, end, first, last)
}

/// A source line that read mode does not show: a blank, the title, a line of only tags.
fn unseen(src: &[&str], k: usize) -> bool {
    let t = src[k].trim();
    t.is_empty() || (k == 0 && t.starts_with("# ")) || t.split_whitespace().all(|w| w.len() > 1 && w.starts_with('#') && !w.starts_with("##"))
}

/// The source lines of a group without the ones read mode does not show at its start.
fn seen(src: &[&str], first: usize, last: usize) -> usize {
    (first..=last).find(|k| !unseen(src, *k)).unwrap_or(first)
}

/// The source line and char under a cursor of the formatted text.
pub fn shown_to_source(shown: &[String], rows: &[usize], src: &[&str], at: (usize, usize)) -> (usize, usize) {
    shown_to_source_in(shown, rows, (&[], &[]), src, at)
}

/// `shown_to_source` with whether each row is code and whether it is a row of an annotation: the
/// decoration of a row of prose is no text, the spaces and bars of a row of code are (NOTE-28);
/// an annotation is no text (DOC-19).
pub fn shown_to_source_in(shown: &[String], rows: &[usize], (code, note): (&[bool], &[bool]), src: &[&str], (row, col): (usize, usize)) -> (usize, usize) {
    // A source shorter than its rows maps only the lines that it has (FAIL-1).
    let rows = &rows[..rows.len().min(src.len())];
    let Some(line) = rows.iter().rposition(|r| *r <= row) else { return (0, 0) };
    let (v, end, first, last) = group(rows, (shown.len(), note), line);
    let first = seen(src, first, last);
    let (view, view_starts, view_skips) = joined_view(&shown[v.min(shown.len())..end.min(shown.len())], !code.get(v).copied().unwrap_or(false));
    let (source, src_starts, skips) = joined_source(&src[first..=last]);
    // A char in the decoration of a row is the first char after it.
    let k = row.saturating_sub(v);
    let i = view_starts.get(k).copied().unwrap_or(0).saturating_add(col.saturating_sub(view_skips.get(k).copied().unwrap_or(0)));
    let j = to_source(&align(&view, &source), i, source.len());
    let (k, c) = split(&src_starts, j);
    (first + k, c + skips[k])
}

/// The formatted row and char of a source line and char.
pub fn source_to_shown(shown: &[String], rows: &[usize], src: &[&str], at: (usize, usize)) -> (usize, usize) {
    source_to_shown_in(shown, rows, (&[], &[]), src, at)
}

/// `source_to_shown` with whether each row is code and whether it is a row of an annotation.
pub fn source_to_shown_in(shown: &[String], rows: &[usize], (code, note): (&[bool], &[bool]), src: &[&str], (line, col): (usize, usize)) -> (usize, usize) {
    let rows = &rows[..rows.len().min(src.len())];
    let Some(&_) = rows.get(line) else { return (rows.last().copied().unwrap_or(0), 0) };
    let (v, end, first, last) = group(rows, (shown.len(), note), line);
    let first = seen(src, first, last).min(line);
    let (view, view_starts, view_skips) = joined_view(&shown[v.min(shown.len())..end.min(shown.len())], !code.get(v).copied().unwrap_or(false));
    let (source, src_starts, skips) = joined_source(&src[first..=last]);
    // A char past the end of its line, as a broken state can give, is the end of the line; a char
    // in the continuation markup of the line is its first char.
    let j = src_starts[line - first] + col.min(src[line].chars().count()).saturating_sub(skips[line - first]);
    let i = to_shown(&align(&view, &source), j).min(view.len().saturating_sub(1));
    let (k, c) = split(&view_starts, i);
    (v + k, c + view_skips.get(k).copied().unwrap_or(0))
}

/// Read → write: the editor cursor on the char of the read cursor.
pub(crate) fn cursor_to_editor(app: &mut App, cmds: &mut Commands) {
    let src: Vec<String> = app.docs.writer().editor().lines.clone();
    let src: Vec<&str> = src.iter().map(String::as_str).collect();
    let shown = crate::core::app::fit::shown(app, Pass::Front);
    let (line, col) = shown_to_source_in(&shown.text, &shown.rows, (&shown.code, &shown.note), &src, app.docs.writer().view().cursor());
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Cursor { row: line, col }));
}

/// Write → read: the read cursor on the char of the editor cursor, in the text as it is now.
pub(crate) fn cursor_to_read(app: &mut App, cmds: &mut Commands) {
    let shown = crate::core::app::fit::read_model(app, cmds);
    let Some(note) = crate::core::app::info::note(app) else { return };
    let lines = crate::core::ui::doc_lines(app, Pass::Front, note);
    let src: Vec<&str> = lines.iter().map(String::as_str).collect();
    let (row, col) = source_to_shown_in(&shown.text, &shown.rows, (&shown.code, &shown.note), &src, (app.docs.writer().editor().row, app.docs.writer().editor().col));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Place { row, col }));
}



#[cfg(test)]
#[path = "cursor_map_tests.rs"]
mod tests;
