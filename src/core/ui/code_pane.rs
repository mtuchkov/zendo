//! The note pane for a code file: the column of the code, and the line numbers on its left. A
//! wrapped line has its number on its first row only.
use super::*;
use crate::text::code::gutter;

/// The line numbers and the text column, `width` chars wide, of a code file of `n` lines.
pub(crate) fn code_column(area: Rect, width: u16, n: usize) -> (Rect, Rect) {
    let all = column(area, width + gutter(n));
    let g = gutter(n).min(all.width / 4);
    (Rect { width: g, ..all }, Rect { x: all.x + g, width: all.width - g, ..all })
}

/// The line numbers of the rows on the screen. `rows` has the first row of each line from the line
/// `line0`; the line of `cursor` shows in the text color.
pub(crate) fn draw_gutter(f: &mut Frame, t: &Theme, area: Rect, rows: (usize, &[usize]), scroll: usize, cursor: Option<usize>) {
    let w = area.width.saturating_sub(1) as usize;
    let lines: Vec<Line> = gutter_rows(rows, scroll, area.height as usize, cursor)
        .into_iter()
        .map(|number| match number {
            Some((l, here)) => Line::styled(format!("{:>w$} ", l + 1), Style::new().fg(if here { t.fg } else { t.dim })),
            None => Line::raw(""),
        })
        .collect();
    f.render_widget(Paragraph::new(lines), area);
}

/// For each row of the screen of `height` rows from `scroll`: the line that starts on it, and
/// whether it is the line of `cursor`. `rows` has the first row of each line from the line `line0`.
pub(crate) fn gutter_rows((line0, rows): (usize, &[usize]), scroll: usize, height: usize, cursor: Option<usize>) -> Vec<Option<(usize, bool)>> {
    let here = cursor.map(|c| line0 + rows.partition_point(|r| *r <= c).saturating_sub(1));
    (scroll..scroll + height).map(|row| rows.binary_search(&row).ok().map(|l| (line0 + l, here == Some(line0 + l)))).collect()
}
