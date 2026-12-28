//! The rows of write mode of a pass from the blocks of the model (DOC-7, DOC-8, DOC-10, BUDGET-1):
//! the window of the document of write mode of the key that the parent makes, with the live block
//! of the cursor line, and the spans of the source of its rows. Before the model holds the text of
//! the editor, a draw that comes before the first fit, the rows are the head over an empty text, a
//! placeholder (VIEW-7). The parent asks for the spans and the words; the rows stay in the editor.
use super::view_write_window::{Window, WindowOf, window, words_of};
use super::{Pass, Writer};
use crate::core::shared::row_span::{RowSpan, Start, WrittenRows, spans_at};
use crate::text::decor::Decor;

/// The key of the rows of write mode and the live cursor line with whether it shows as source.
pub(super) type WriteKey = (u64, (usize, bool));

/// The window of write mode and the spans of its rows.
pub(super) struct Written {
    pub window: Window,
    pub spans: Vec<RowSpan>,
}

impl Writer {
    /// The rows of write mode of the pass for the key and the cursor line `(key, at)`, under `head`
    /// rows of the head, on a screen of `height` rows: the spans of the rows, the rows in all and
    /// the row of each source line of the window (DOC-10, NOTE-32). The key holds the width.
    pub fn written_rows_in(
        &self,
        pass: Pass,
        (key, at): WriteKey,
        head: usize,
        height: usize,
    ) -> WrittenRows {
        let shown = self.written_in(pass, (key, at), head, height, Decor::none());
        WrittenRows {
            spans: shown.spans,
            total: shown.window.total,
            line0: shown.window.line0,
            line_rows: shown.window.line_rows,
        }
    }

    /// The words of the text of write mode of the pass for `(key, at)`, and the row of the view of
    /// the word after the first `limit` words under `head` rows of the head; none before the model
    /// holds the text (DOC-10).
    pub fn written_words_in(
        &self,
        pass: Pass,
        (key, at): WriteKey,
        (head, limit): (usize, usize),
    ) -> (usize, Option<usize>) {
        let seen = self.seen(pass);
        let found = seen
            .written_document()
            .filter(|d| d.key() == key)
            .and_then(|d| Some((d.kept(), d.live().filter(|l| (l.cursor, l.raw) == at)?)))
            .filter(|(kept, live)| kept.block_of_line(live.cursor).is_some());
        found.map_or((0, None), |(kept, live)| {
            words_of(kept, live, (head, limit))
        })
    }

    /// The window of write mode of the pass and the spans of its rows, with the highlight of
    /// `decor`.
    pub(super) fn written_in(
        &self,
        pass: Pass,
        (key, at): WriteKey,
        head: usize,
        height: usize,
        decor: &Decor,
    ) -> Written {
        let seen = self.seen(pass);
        let model = seen.written_document().filter(|d| d.key() == key);
        let found =
            model.and_then(|d| Some((d.kept(), d.live().filter(|l| (l.cursor, l.raw) == at)?)));
        let scroll = seen.reader().scroll();
        let shown = found.and_then(|(kept, live)| {
            window(&WindowOf {
                kept,
                live,
                head,
                scroll,
                height,
                word_limit: 0,
                decor,
            })
        });
        let window = shown.unwrap_or_else(|| Window {
            first: head,
            total: head,
            ..Window::default()
        });
        let e = seen.editor();
        let n = window
            .line_rows
            .len()
            .min(e.lines.len().saturating_sub(window.line0));
        let lines = &e.lines[window.line0..window.line0 + n];
        let spans = spans_of(lines, &window, (e.row, e.col), (scroll, height));
        Written { window, spans }
    }
}

/// The rows on the screen as spans of the source `lines`, which start at the first line of the
/// rows `shown`, in the order of the rows: each heading is a row of the text in its place, as in
/// read mode (NOTE-52). Only the rows that a key or the wheel reaches have a span: the screen of
/// `height` rows at `scroll` with a screen above and below it, and a screen of rows on each side of
/// the cursor at `at`; a line of many rows makes no span of each of them (BUDGET-1).
pub(super) fn spans_of(
    lines: &[String],
    shown: &Window,
    at: (usize, usize),
    view: (usize, usize),
) -> Vec<RowSpan> {
    let line_rows = &shown.line_rows[..lines.len()];
    let kept = kept_starts(&shown.starts, at, view);
    spans_at(lines, shown.line0, (&shown.starts, line_rows), &kept)
}

/// The indices of the starts of the rows that have a span: the rows of the screen of `height` rows
/// at `scroll` and of a screen above and below it, and a screen of rows on each side of the row of
/// the cursor at `at`, which a move of a page reaches.
fn kept_starts(
    starts: &[Start],
    at: (usize, usize),
    (scroll, height): (usize, usize),
) -> Vec<usize> {
    let h = height.max(1);
    let near = scroll.saturating_sub(h)..scroll + 2 * h;
    let cursor = starts.iter().rposition(|s| s.1 <= at).unwrap_or(0);
    let around = cursor.saturating_sub(h)..cursor + h + 1;
    (0..starts.len())
        .filter(|k| near.contains(&starts[*k].0) || around.contains(k))
        .collect()
}

#[cfg(test)]
#[path = "view_write_rows_tests.rs"]
mod tests;
