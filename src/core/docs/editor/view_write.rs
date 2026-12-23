//! The view of write mode of the editor (COMP-1, VIEW-1, DOC-7, DOC-10): the rows of the window of
//! the document of write mode of a pass under the head that the parent makes, the row of the cursor
//! as its source, the selection over the occurrences of the name under the cursor (NAV-28), the
//! cursor row and the confusing rows, the line numbers of a code file, the arrow of "say it here"
//! and the cursor (LAYOUT-3). The parent lends plain facts; the draw changes nothing and colors only
//! the rows of the screen (MODEL-7, BUDGET-1).
use super::view_write_rows::{WriteKey, Written};
use super::view_write_window::Window;
use super::{Pass, Writer};
use crate::core::shared::gutter::draw_gutter;
use crate::core::shared::paint::{
    Mark, confusing, confusing_in, cursor_line, occurrences_on, paint, say_arrow, selection_bg,
    tint,
};
use crate::core::shared::row_span::{RowSpan, cursor_span};
use crate::core::shared::theme::Theme;
use crate::text::decor::Decor;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;

/// A selected row: the row, and the columns `from..to` of the selection on it.
type Selected = (usize, usize, usize);

/// The rows of write mode as the draw has them: the head, the window and its spans, the theme of
/// the rows, and the row of the cursor as its source.
struct Shown<'a> {
    head: &'a [Line<'static>],
    written: Written,
    ink: &'a Theme,
    raw: Option<(usize, Line<'static>)>,
}

impl Shown<'_> {
    /// The row `i` of the view: the row of the cursor as source, a row of the head, or a row of the
    /// text in the colors of the theme of the rows; empty outside the rows that it has.
    fn row(&self, i: usize) -> Line<'static> {
        if let Some((_, line)) = self.raw.as_ref().filter(|(row, _)| *row == i) {
            return line.clone();
        }
        if let Some(line) = self.head.get(i) {
            return line.clone();
        }
        let w = &self.written.window;
        i.checked_sub(w.first)
            .and_then(|k| w.body.get(k))
            .map(|row| row.line(self.ink))
            .unwrap_or_default()
    }
}

impl Writer {
    /// Draw write mode of the editor of the pass `pass` in the pane `area`: the rows of `(key, at)`
    /// under the rows `head`, with the title on the source line `title`, in the text column `col`
    /// (the row of the cursor can go on into the margin), the line numbers in `gut` when `code`.
    /// The rows take the colors of `ink`, the marks of `t`, the code the highlight of `decor`. The
    /// cursor shows when `cursor_shows`; the confusing source lines `review` have their rows
    /// tinted; `occurrences` are the source line, the chars `from..to` and whether it is written
    /// of each occurrence of the name under the cursor.
    pub fn draw_write(
        &self,
        f: &mut Frame,
        pass: Pass,
        (area, gut, col, code): (Rect, Rect, Rect, bool),
        (key, head, title): (WriteKey, &[Line<'static>], Option<usize>),
        (t, ink, decor): (&Theme, &Theme, &Decor),
        (cursor_shows, review, occurrences): (bool, &[usize], &[Mark]),
    ) {
        let seen = self.seen(pass);
        let size = (usize::from(col.height), usize::from(col.width));
        let written = self.written_in(pass, key, (head.len(), title), size, decor);
        let e = seen.editor();
        let at = (e.row, e.col);
        let cur = cursor_span(&written.spans, at).unwrap_or(0);
        let (vrow, vx) = written
            .spans
            .get(cur)
            .map_or((0, 0), |s| (s.row, s.x_of(at)));
        // The cursor row shows the source of its own words: the rows around it keep their wrap.
        // Code shows its source on every row.
        let raw = written
            .spans
            .get(cur)
            .filter(|s| s.row < written.window.total && !code)
            .map(|s| (s.row, Line::styled(s.text(), Style::new().fg(t.fg))));
        let shown = Shown {
            head,
            written,
            ink,
            raw,
        };
        let scroll = seen.reader().scroll();
        let marks = occurrence_marks(occurrences, &shown.written.spans);
        let selected = self.selected_rows(pass, &shown.written.spans, cur);
        let rows = screen_rows(&shown, t, (scroll, size, vrow), (review, &marks, &selected));
        // The markup of the cursor row can make it longer than the column: it shows on the margin.
        let wide = Rect {
            width: (area.x + area.width)
                .saturating_sub(col.x)
                .min(col.width + 12),
            ..col
        };
        f.render_widget(Paragraph::new(rows), wide);
        let window = &shown.written.window;
        if code {
            draw_gutter(
                f,
                t,
                gut,
                (window.line0, &window.line_rows),
                scroll,
                Some(vrow),
            );
        }
        if let Some(row) = self.say_row_written(pass, window, (vrow, title)) {
            say_arrow(f, t, (area, col), (row, scroll));
        }
        if cursor_shows {
            f.set_cursor_position((
                col.x + vx.min(wide.width as usize) as u16,
                col.y + vrow.saturating_sub(scroll) as u16,
            ));
        }
    }

    /// The row of the mark of "say it here" in the file of the pass: the cursor row `vrow` when the
    /// mark is on the line of the cursor, the first row for the line of the title, else the row of
    /// its line in the window.
    fn say_row_written(
        &self,
        pass: Pass,
        window: &Window,
        (vrow, title): (usize, Option<usize>),
    ) -> Option<usize> {
        let line = self.say_line_in(pass)?;
        if line == self.cursor_in(pass).0 {
            Some(vrow)
        } else if title == Some(line) {
            Some(0)
        } else {
            line.checked_sub(window.line0)
                .and_then(|k| window.line_rows.get(k))
                .copied()
        }
    }

    /// The selected rows: `(row, from, to)` in columns. The cursor row is exact; the others are
    /// whole.
    fn selected_rows(&self, pass: Pass, spans: &[RowSpan], cur: usize) -> Vec<Selected> {
        let Some((a, b)) = self.selection_in(pass) else {
            return Vec::new();
        };
        spans
            .iter()
            .enumerate()
            .filter_map(|(k, s)| {
                let start = s.chars.first().map_or(s.end, |c| c.0);
                if k == cur {
                    let (from, to) = (s.x_of(a.max(start)), s.x_of(b.min(s.end)));
                    (from < to).then_some((s.row, from, to))
                } else {
                    (start < b && s.end > a).then_some((s.row, 0, usize::MAX))
                }
            })
            .collect()
    }
}

/// The occurrences `list` (a source line, its chars `from..to`, and whether it is written there)
/// on the rows of the spans `spans`: the row, the cells of the name, and whether it is written.
fn occurrence_marks(list: &[Mark], spans: &[RowSpan]) -> Vec<Mark> {
    list.iter()
        .filter_map(|&(line, from, to, writes)| {
            let span = &spans[cursor_span(spans, (line, from))?];
            let inside = span.chars.iter().any(|(p, _)| *p == (line, to - 1));
            inside.then(|| {
                (
                    span.row,
                    span.x_of((line, from)),
                    span.x_of((line, to)),
                    writes,
                )
            })
        })
        .collect()
}

/// The `h` rows of the screen from the row `scroll`: the selection over the occurrences of the
/// name under the cursor, the cursor row `vrow`, and the confusing rows of the source lines
/// `review`.
fn screen_rows(
    shown: &Shown,
    t: &Theme,
    (scroll, (h, w), vrow): (usize, (usize, usize), usize),
    (review, occurrences, lit): (&[usize], &[Mark], &[Selected]),
) -> Vec<Line<'static>> {
    let window = &shown.written.window;
    let marks = confusing_in(
        review.iter().copied(),
        (window.line0, &window.line_rows),
        window.first + window.body.len(),
    );
    let sel_bg = selection_bg(t, false);
    (scroll..window.total)
        .take(h)
        .map(|i| (i, shown.row(i)))
        .map(|(i, l)| match lit.iter().find(|(row, ..)| *row == i) {
            // The selection stands over the occurrences (NAV-28).
            Some((_, a, b)) => paint(occurrences_on(l, i, occurrences, t), *a, *b, sel_bg),
            None if i == vrow => occurrences_on(tint(l, cursor_line(t), w), i, occurrences, t),
            None if marks.contains(&i) => tint(l, confusing(t), w),
            None => occurrences_on(l, i, occurrences, t),
        })
        .collect()
}

#[cfg(test)]
#[path = "view_write_tests.rs"]
mod tests;
