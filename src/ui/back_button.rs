//! The back button of a jump inside a document: left of the line where the jump landed, in read
//! mode, in the margin of the note pane (docs/zendo/panes/jumps.md: JUMP-1, JUMP-2).
use super::*;
use crate::text::select::Region;

/// Draw the back button of the last jump of the open document while its line is on the screen,
/// and keep its place for a click. The button is ` ↩ ` with a space before the text where the
/// margin has room, else `↩`; it never leaves the note pane.
pub(crate) fn draw_back(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme) {
    fr.back_button = None;
    let text = fr.regions.iter().find(|(r, _)| *r == Region::Note).map(|(_, r)| *r);
    let pane = fr.pane_rects.iter().find(|(p, _)| *p == Focus::Note).map(|(_, r)| *r);
    let (Some(text), Some(pane), Some(jump)) = (text, pane, app.last_jump().filter(|_| app.mode == Mode::Read)) else { return };
    let Some(&row) = fr.read_rows.get((jump.line as usize).saturating_sub(1)) else { return };
    let Some(dy) = row.checked_sub(app.reader.scroll()).filter(|dy| *dy < text.height as usize) else { return };
    let margin = text.x.saturating_sub(pane.x);
    let (mark, w) = if margin >= 4 { (" ↩ ", 3) } else { ("↩", 1) };
    if margin < w + 1 {
        return;
    }
    let r = Rect { x: text.x - w - 1, y: text.y + dy as u16, width: w, height: 1 };
    f.render_widget(Paragraph::new(mark).style(Style::new().bg(t.add).fg(t.bg)), r);
    fr.back_button = Some(r);
}

impl Cache {
    /// The back button of a jump on the screen (JUMP-2).
    pub fn back_button(&self) -> Option<Rect> {
        self.back_button
    }
}
