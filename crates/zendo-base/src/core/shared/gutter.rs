//! The line numbers on the left of a code file: a wrapped line has its number on its first row
//! only. A drawing function of the rows, with no model and no decision.
use super::theme::Theme;
use ratatui_core::layout::Rect;
use ratatui_core::style::Style;
use ratatui_core::terminal::Frame;
use ratatui_core::text::Line;
use ratatui_widgets::paragraph::Paragraph;

/// The line numbers of the rows on the screen. `rows` has the first row of each line from the line
/// `line0`; the line of `cursor` shows in the text color.
pub fn draw_gutter(
    f: &mut Frame,
    t: &Theme,
    area: Rect,
    rows: (usize, &[usize]),
    scroll: usize,
    cursor: Option<usize>,
) {
    let w = area.width.saturating_sub(1) as usize;
    let lines: Vec<Line> = gutter_rows(rows, scroll, area.height as usize, cursor)
        .into_iter()
        .map(|number| match number {
            Some((l, here)) => Line::styled(
                format!("{:>w$} ", l + 1),
                Style::new().fg(if here { t.fg } else { t.dim }),
            ),
            None => Line::raw(""),
        })
        .collect();
    f.render_widget(Paragraph::new(lines), area);
}

/// For each row of the screen of `height` rows from `scroll`: the line that starts on it, and
/// whether it is the line of `cursor`. `rows` has the first row of each line from the line `line0`;
/// the lines of a joined paragraph of a rendered comment share a row, which shows the first of them
/// (FILES-121).
pub fn gutter_rows(
    (line0, rows): (usize, &[usize]),
    scroll: usize,
    height: usize,
    cursor: Option<usize>,
) -> Vec<Option<(usize, bool)>> {
    let first = |row: usize| rows.partition_point(|r| *r < row);
    let here = cursor
        .and_then(|c| rows.get(rows.partition_point(|r| *r <= c).saturating_sub(1)))
        .map(|r| line0 + first(*r));
    (scroll..scroll + height)
        .map(|row| {
            Some(first(row))
                .filter(|l| rows.get(*l) == Some(&row))
                .map(|l| (line0 + l, here == Some(line0 + l)))
        })
        .collect()
}

#[cfg(test)]
#[path = "gutter_tests.rs"]
mod tests;
