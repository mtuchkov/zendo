//! The marks over the rows of read mode: the cursor line, the occurrences and the selection, the
//! `[ → spec ]` button and the arrow of "say it here".
use super::{
    Cache, Frame, Line, Mark, Modifier, Paragraph, ReadShown, Rect, Span, Style, Theme,
    UnicodeWidthStr, confusing, cursor_line, delta, paint, paint_marks, tint,
};
use crate::core::app::SPEC_BUTTON;
use crate::core::editor::Reader;
use crate::text::boxtable::Range;

/// The selection in a table (PANES-34), with the first row of the rows that it is of and those
/// rows: the rows around its ends, within the reach of a table (PANES-35).
pub(super) type InTable = (Range, usize, Vec<String>);

/// The rows of the screen from the window `shown`, `h` rows from `scroll` in a column `w` wide:
/// the confusing rows `marks` tinted, and with the reader `view` of the pane in focus, its cursor
/// line, the occurrences and the selection over them (DOC-10).
pub(super) fn screen_rows(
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
            Some(view) => mark_row(view, shown, t, i, l, w, (table, occurrences)),
            None => l,
        })
        .collect()
}

/// The cursor line, the occurrences of the name under the cursor (NAV-28) and the selection over
/// them on one row; `table` is the selection in a table (PANES-34).
fn mark_row(
    view: &Reader,
    shown: &ReadShown,
    t: &Theme,
    i: usize,
    l: Line<'static>,
    width: usize,
    (table, occurrences): (Option<&InTable>, &[Mark]),
) -> Line<'static> {
    let l = if i == view.row() {
        tint(l, cursor_line(t), width)
    } else {
        l
    };
    let l = paint_marks(l, i, occurrences, t);
    if let Some((r, first, text)) = table {
        return match i.checked_sub(*first).and_then(|k| r.chars(text, k)) {
            Some((a, b)) => paint(l, a, b, delta::mix(t.bg, t.acc2, 0.42)),
            None => l,
        };
    }
    match view.selection() {
        Some(((r1, c1), (r2, c2))) if i >= r1 && i <= r2 => {
            let n = shown.text_of(i).trim_end().chars().count();
            let from = if i == r1 { c1 } else { 0 };
            let to = if i == r2 { c2 + 1 } else { n.max(1) };
            paint(l, from, to, delta::mix(t.bg, t.acc2, 0.42))
        }
        _ => l,
    }
}

/// `[ → spec ]` at the right end of the row of `rows` that starts with `date`, when it fits there.
/// `scroll`: the first row of the note on the screen.
pub(crate) fn spec_button_on(
    f: &mut Frame,
    fr: &mut Cache,
    t: &Theme,
    col: Rect,
    (date, rows): (&str, &[String]),
    scroll: usize,
) {
    let Some(row) = rows.iter().position(|r| r.starts_with(date)) else {
        return;
    };
    let Some(y) = row.checked_sub(scroll).filter(|y| *y < col.height as usize) else {
        return;
    };
    let used = rows[row].trim_end().width();
    let w = SPEC_BUTTON.width();
    if used + 2 + w > col.width as usize {
        return;
    }
    let r = Rect {
        x: col.right() - w as u16,
        y: col.y + y as u16,
        width: w as u16,
        height: 1,
    };
    let button = Line::from(vec![
        Span::styled("[ ", Style::new().fg(t.dim)),
        Span::styled("→ spec", Style::new().fg(t.acc)),
        Span::styled(" ]", Style::new().fg(t.dim)),
    ]);
    f.render_widget(Paragraph::new(button), r);
    fr.spec_button = Some(r);
}

/// The arrow of "say it here": in the empty space left of the marked row `row` of the column
/// `col`, whose first row on the screen is `scroll`.
pub(crate) fn say_arrow(
    f: &mut Frame,
    t: &Theme,
    (area, col): (Rect, Rect),
    (row, scroll): (usize, usize),
) {
    let h = col.height as usize;
    if row < scroll || row >= scroll + h || col.x < area.x + 2 {
        return;
    }
    let y = col.y + (row - scroll) as u16;
    let arrow = Span::styled("→", Style::new().fg(t.acc).add_modifier(Modifier::BOLD));
    f.render_widget(
        Paragraph::new(Line::from(arrow)),
        Rect {
            x: col.x - 2,
            y,
            width: 1,
            height: 1,
        },
    );
}
