//! The back button of the navigation history: left of the line where the last move landed, while
//! that place is the current one, in read mode, in the margin of the note pane
//! (docs/zendo/panes/jumps.md: JUMP-1, JUMP-2; docs/zendo/panes/history.md).
use super::{App, Cache, Focus, Frame, Mode, Paragraph, Rect, Style, Theme, read_geometry};
use crate::core::app::jumps;
use crate::core::app::query;
use crate::text::select::Region;

/// The forms of the button, widest first: the mark, its width, and the gap before the text.
const FORMS: [(&str, u16, u16); 3] = [(" ↩ ", 3, 1), ("↩", 1, 1), ("↩", 1, 0)];

/// Draw the back button of the last move into the open document while its line is on the screen,
/// and keep its place for a click. The button takes the widest form that fits between the rule at
/// the left of the note pane and the text: it never stands on another pane or on the rule (JUMP-7).
pub(crate) fn draw_back(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme) {
    let pass = fr.pass;
    fr.back_button = None;
    let text = fr
        .regions
        .iter()
        .find(|(r, _)| *r == Region::Note)
        .map(|(_, r)| *r);
    let pane = fr
        .pane_rects
        .iter()
        .find(|(p, _)| *p == Focus::Note)
        .map(|(_, r)| *r);
    let (Some(text), Some(pane), Some(line)) = (
        text,
        pane,
        jumps::landing(app).filter(|_| query::docs(app).writer().seen(pass).mode() == Mode::Read),
    ) else {
        return;
    };
    let Some(rows) = read_geometry(app, pass, pane) else {
        return;
    };
    let Some(&row) = rows.rows.get((line as usize).saturating_sub(1)) else {
        return;
    };
    let Some(dy) = row
        .checked_sub(query::docs(app).writer().seen(pass).view().scroll())
        .filter(|dy| *dy < text.height as usize)
    else {
        return;
    };
    // A pane on the left has its rule at `pane.x`; a press on the button wins over the move of
    // the edge next to it (`mouse_in`).
    let free = pane.x + u16::from(pane.x > 0);
    let Some((mark, x, w)) = FORMS.iter().find_map(|&(m, w, gap)| {
        text.x
            .checked_sub(w + gap)
            .filter(|x| *x >= free)
            .map(|x| (m, x, w))
    }) else {
        return;
    };
    let r = Rect {
        x,
        y: text.y + dy as u16,
        width: w,
        height: 1,
    };
    f.render_widget(
        Paragraph::new(mark).style(Style::new().bg(t.add).fg(t.bg)),
        r,
    );
    fr.back_button = Some(r);
}
