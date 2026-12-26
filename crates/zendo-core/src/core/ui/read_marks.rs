//! The `[ → spec ]` button over the rows of a note. The editor draws the marks of its rows: the
//! cursor line, the occurrences, the selection and the arrow of "say it here"
//! (`core::shared::paint::say_arrow`).
use super::{Cache, Frame, Line, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr};
use crate::core::app::SPEC_BUTTON;

/// `[ → spec ]` at the right end of the row of `rows` that starts with `date`, when it fits there.
/// `scroll`: the first row of the note on the screen.
pub(in crate::core) fn spec_button_on(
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
