//! The back button of a jump inside a document: left of the line where the jump landed, in read
//! mode (docs/zendo/panes/jumps.md: JUMP-1, JUMP-2).
use super::*;
use crate::text::select::Region;

/// The button: an arrow on the add color, as wide as its mark and a space on each side.
const BUTTON: &str = " ↩ ";

/// Draw the back button of the last jump of the open document while its line is on the screen,
/// and keep its place for a click.
pub(crate) fn draw_back(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme) {
    fr.back_button = None;
    let text = fr.regions.iter().find(|(r, _)| *r == Region::Note).map(|(_, r)| *r);
    let (Some(text), Some(jump)) = (text, app.last_jump().filter(|_| app.mode == Mode::Read)) else { return };
    let Some(&row) = fr.read_rows.get((jump.line as usize).saturating_sub(1)) else { return };
    let w = BUTTON.width() as u16;
    let Some(dy) = row.checked_sub(app.reader.scroll()).filter(|dy| *dy < text.height as usize && text.x > w) else { return };
    let r = Rect { x: text.x - w - 1, y: text.y + dy as u16, width: w, height: 1 };
    f.render_widget(Paragraph::new(BUTTON).style(Style::new().bg(t.add).fg(t.bg)), r);
    fr.back_button = Some(r);
}

impl Cache {
    /// The back button of a jump on the screen (JUMP-2).
    pub fn back_button(&self) -> Option<Rect> {
        self.back_button
    }
}
