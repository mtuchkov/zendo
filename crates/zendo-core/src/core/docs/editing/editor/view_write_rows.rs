//! The rows of write mode of a pass from the blocks of the model (DOC-7, DOC-8, DOC-10, BUDGET-1):
//! the window of the document of write mode of the key that the parent makes, with the live block
//! of the cursor line, and the spans of the source of its rows. Before the model holds the text of
//! the editor, a draw that comes before the first fit, the rows are the head over an empty text, a
//! placeholder (VIEW-7). The parent asks for the spans and the words; the rows stay in the editor.
use super::view_write_window::{Window, WindowOf, window, words_of};
use super::{Pass, Writer};
use crate::core::shared::row_span::{RowSpan, Start, WrittenRows, spans_at};
use crate::text::decor::Decor;
use crate::text::editor;

/// The key of the rows of write mode and the live cursor line with whether it shows as source.
pub(super) type WriteKey = (u64, (usize, bool));

/// The window of write mode and the spans of its rows.
pub(super) struct Written {
    pub window: Window,
    pub spans: Vec<RowSpan>,
}

impl Writer {
    /// The rows of write mode of the pass for the key and the cursor line `(key, at)`, under `head`
    /// rows of the head with the title on the source line `title`, on a screen of `height` rows of
    /// `width` columns: the spans of the rows, the rows in all and the row of each source line of
    /// the window (DOC-10, NOTE-32).
    pub fn written_rows_in(
        &self,
        pass: Pass,
        (key, at): WriteKey,
        (head, title): (usize, Option<usize>),
        (height, width): (usize, usize),
    ) -> WrittenRows {
        let shown = self.written_in(
            pass,
            (key, at),
            (head, title),
            (height, width),
            Decor::none(),
        );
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

    /// The source line of the title of the text of the editor of the pass (`title_line`).
    pub fn title_line_in(&self, pass: Pass) -> Option<usize> {
        title_line(&self.seen(pass).editor().lines)
    }

    /// The window of write mode of the pass and the spans of its rows, with the highlight of
    /// `decor`.
    pub(super) fn written_in(
        &self,
        pass: Pass,
        (key, at): WriteKey,
        (head, title): (usize, Option<usize>),
        (height, width): (usize, usize),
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
        let spans = spans_of(
            lines,
            &window,
            title,
            (e.row, e.col),
            (scroll, height),
            width,
        );
        Written { window, spans }
    }
}

/// The rows on the screen as spans of the source `lines`, which start at the first line of the
/// rows `shown`, in the order of the rows: the title rows in the head, when the title is in the
/// rows, then the rows of the text where they start. Only the rows that a key or the wheel reaches
/// have a span: the screen of `height` rows at `scroll` with a screen above and below it, and a
/// screen of rows on each side of the cursor at `at`; a line of many rows makes no span of each of
/// them (BUDGET-1).
///
/// The title can come after the front matter, whose rows are under the head (#74): the rows of the
/// text end before the title line, and the title rows end with it (NOTE-30, NOTE-32).
pub(super) fn spans_of(
    lines: &[String],
    shown: &Window,
    title: Option<usize>,
    at: (usize, usize),
    view: (usize, usize),
    w: usize,
) -> Vec<RowSpan> {
    let line0 = shown.line0;
    let title = title.filter(|i| (line0..line0 + lines.len()).contains(i));
    let mut line_rows = shown.line_rows[..lines.len()].to_vec();
    // The title line starts on no row of the text: no row of the text reaches into it.
    if let Some(i) = title {
        line_rows[i - line0] = usize::MAX;
    }
    let starts = title.map_or_else(Vec::new, |i| title_starts(&lines[i - line0], i, at, w));
    let all: Vec<usize> = (0..starts.len()).collect();
    let mut spans = spans_at(lines, line0, (&starts, &line_rows), &all);
    let starts = &shown.starts;
    let kept = kept_starts(starts, at, view);
    spans.extend(spans_at(lines, line0, (starts, &line_rows), &kept));
    spans
}

/// The starts of the rows of the title line `line`, the source line `i`, in the head: its rows of
/// the width `w` while the cursor at `at` is on it, else one row.
fn title_starts(line: &str, i: usize, at: (usize, usize), w: usize) -> Vec<Start> {
    if i != at.0 {
        return vec![(0, (i, 0), 0)];
    }
    editor::wrap_line(line, w)
        .into_iter()
        .enumerate()
        .map(|(k, (a, _))| (k, (i, a), 0))
        .collect()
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

/// The source line of the title: the first line with text after the front matter, when it is `# `.
pub(super) fn title_line(lines: &[String]) -> Option<usize> {
    let front = lines.first().is_some_and(|l| l.trim() == "---");
    let after = if front {
        lines
            .iter()
            .skip(1)
            .position(|l| l.trim() == "---")
            .map_or(0, |k| k + 2)
    } else {
        0
    };
    let i = (after..lines.len()).find(|k| !lines[*k].trim().is_empty())?;
    lines[i].starts_with("# ").then_some(i)
}

#[cfg(test)]
#[path = "view_write_rows_tests.rs"]
mod tests;
