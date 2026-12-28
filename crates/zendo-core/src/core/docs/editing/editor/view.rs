//! The view of the editor (COMP-1, VIEW-1, DOC-10): read mode of one pass, drawn from the model. It
//! draws the rows of the window of the document of the key that the parent makes, with the
//! confusing rows tinted, and where the keys go the cursor line, the occurrences of the name under
//! the cursor (NAV-28) and the selection over them, also in a table (PANES-34), the line numbers of
//! a code file and the block cursor (LAYOUT-3). The parent lends plain facts: the areas, the key
//! and the rows of the head, the theme, the cache of the view, and the marks that it knows from
//! other components. The draw changes nothing and copies only the rows of the window (BUDGET-1).
use super::view_window::{ReadShown, model_text, over_limit_row, window};
use super::{Pass, Reader, Writer};
use crate::core::shared::gutter::draw_gutter;
use crate::core::shared::paint::{
    Mark, confusing, confusing_in, cursor_line, paint, paint_marks, selection_bg, tint,
};
use crate::core::shared::read_rows::RowsOf;
use crate::core::shared::theme::Theme;
use crate::text::boxtable::{self, REACH};
use crate::text::decor::Decor;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use unicode_width::UnicodeWidthChar;

/// The selection in a table (PANES-34), with the first row of the rows that it is of and those
/// rows: the rows around its ends, within the reach of a table (PANES-35).
type InTable = (boxtable::Range, usize, Vec<String>);

impl Writer {
    /// Draw read mode of the editor of the pass `pass`: the rows of the document of the key `key`
    /// under the rows `head` in the text column `col`, the line numbers in `gut` when `code`, in
    /// the theme `t` with the highlight of `decor`. While `active`, the keys go to the view: the
    /// cursor line, the occurrences `occurrences` (rows and chars of the rows), the selection and
    /// the block cursor show. The confusing source lines `review` have their rows tinted. Before
    /// the model has the rows of the key, a draw before the first fit, the pane is empty (VIEW-7).
    pub fn draw(
        &self,
        f: &mut Frame,
        pass: Pass,
        (gut, col, code): (Rect, Rect, bool),
        (key, head): (u64, &[Line<'static>]),
        (t, decor): (&Theme, &Decor),
        (active, review, occurrences): (bool, &[usize], &[Mark]),
    ) {
        let reader = self.seen(pass).reader();
        let (scroll, h, w) = (
            reader.scroll(),
            usize::from(col.height),
            usize::from(col.width),
        );
        let shown =
            self.document()
                .filter(|d| d.key() == key)
                .map_or_else(ReadShown::default, |d| {
                    let of = RowsOf {
                        kept: d.kept(),
                        head,
                        scroll,
                        height: h,
                        decor,
                    };
                    window(&of, t)
                });
        let marks = confusing_in(
            review.iter().copied(),
            (shown.line0, &shown.line_rows),
            shown.end,
        );
        let table = active.then(|| self.table_of(reader)).flatten();
        let rows = screen_rows(
            active.then_some(reader),
            &shown,
            t,
            (scroll, h, w),
            (&marks, table.as_ref(), occurrences),
        );
        f.render_widget(Paragraph::new(rows), col);
        if code {
            let cursor = active.then_some(reader.row());
            draw_gutter(f, t, gut, (shown.line0, &shown.line_rows), scroll, cursor);
        }
        if active {
            place_cursor(f, reader, &shown, col);
        }
    }

    /// The words of the document of read mode of the key `key` under `head` rows of the head, and
    /// the row of the word after the first `limit` words; none before the model has those rows
    /// (DOC-10).
    pub fn read_words(&self, key: u64, head: usize, limit: usize) -> (usize, Option<usize>) {
        self.document()
            .filter(|d| d.key() == key)
            .map_or((0, None), |d| {
                (d.kept().totals().1, over_limit_row(d.kept(), head, limit))
            })
    }

    /// The selection of the reader `view` in a table of the document (PANES-34).
    fn table_of(&self, view: &Reader) -> Option<InTable> {
        let (anchor, cursor) = (view.anchor()?, view.cursor());
        let rows = anchor.0.min(cursor.0).saturating_sub(REACH)..anchor.0.max(cursor.0) + REACH + 1;
        let text = self
            .document()
            .map(|d| model_text(d.head(), d.kept(), rows.clone()))
            .unwrap_or_default();
        let first = rows.start;
        let range = boxtable::in_table(
            &text,
            (anchor.0 - first, anchor.1),
            (cursor.0 - first, cursor.1),
            None,
        )?;
        Some((range, first, text))
    }
}

/// The rows of the screen from the window `shown`, `h` rows from `scroll` in a column `w` wide:
/// the confusing rows `marks` tinted, and with the reader `view` of the editor where the keys go,
/// its cursor line, the occurrences and the selection over them (DOC-10).
fn screen_rows(
    view: Option<&Reader>,
    shown: &ReadShown,
    t: &Theme,
    (scroll, h, w): (usize, usize, usize),
    (marks, table, occurrences): (&[usize], Option<&InTable>, &[Mark]),
) -> Vec<Line<'static>> {
    (scroll..(scroll + h).min(shown.rows().end))
        .filter_map(|i| Some((i, shown.lines.get(i.checked_sub(shown.first)?)?.clone())))
        .map(|(i, l)| {
            (
                i,
                if marks.contains(&i) {
                    tint(l, confusing(t), w)
                } else {
                    l
                },
            )
        })
        .map(|(i, l)| match view {
            Some(view) => mark_row(view, shown, t, (i, l, w), (table, occurrences)),
            None => l,
        })
        .collect()
}

/// The cursor line, the occurrences of the name under the cursor (NAV-28) and the selection over
/// them on the row `i`, `l`, of a column `width` wide; `table` is the selection in a table
/// (PANES-34).
fn mark_row(
    view: &Reader,
    shown: &ReadShown,
    t: &Theme,
    (i, l, width): (usize, Line<'static>, usize),
    (table, occurrences): (Option<&InTable>, &[Mark]),
) -> Line<'static> {
    let l = if i == view.row() {
        tint(l, cursor_line(t), width)
    } else {
        l
    };
    let l = paint_marks(l, i, occurrences, t);
    let bg = selection_bg(t, false);
    if let Some((r, first, text)) = table {
        return match i.checked_sub(*first).and_then(|k| r.chars(text, k)) {
            Some((a, b)) => paint(l, a, b, bg),
            None => l,
        };
    }
    match view.selection() {
        Some(((r1, c1), (r2, c2))) if i >= r1 && i <= r2 => {
            let n = shown.text_of(i).trim_end().chars().count();
            let from = if i == r1 { c1 } else { 0 };
            let to = if i == r2 { c2 + 1 } else { n.max(1) };
            paint(l, from, to, bg)
        }
        _ => l,
    }
}

/// The block cursor on the current char of the window `shown` in the column `col`, when its row is
/// on the screen; the terminal makes it blink.
fn place_cursor(f: &mut Frame, view: &Reader, shown: &ReadShown, col: Rect) {
    let (h, scroll, row) = (usize::from(col.height), view.scroll(), view.row());
    if row >= scroll && row < scroll + h {
        let x: usize = shown
            .text_of(row)
            .chars()
            .take(view.col())
            .map(|c| c.width().unwrap_or(0))
            .sum();
        f.set_cursor_position((
            col.x + (x as u16).min(col.width.saturating_sub(1)),
            col.y + (row - scroll) as u16,
        ));
    }
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
