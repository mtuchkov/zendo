//! The marks over the rows of a note: the `[ → spec ]` button and the arrow of "say it here". The
//! editor draws the marks of its rows: the cursor line, the occurrences and the selection.
use super::{Cache, Frame, Line, Modifier, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr};
use crate::core::app::SPEC_BUTTON;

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
