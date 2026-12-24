//! The background line above the chat input: the background processes draw it, with a `×` to stop
//! each, and under `⏷` the list of all of them above the line (VIEW-1; docs/zendo/background.md:
//! BG-1, BG-3; docs/zendo/background-line.md: BG-8, BG-11, BG-12).
use super::{App, Cache, Frame, Rect, Style, Theme};
use crate::core::app::query;
use crate::core::app::side_info;

/// The rows of the background area: the line, and the list while it is open.
pub(in crate::core) fn height(app: &App) -> u16 {
    query::leaving(app).height(&side_info::thread_key(app))
}

/// Draw the line and the open list of the thread that the chat shows, and keep the places of the
/// mark, of the names and of the `×` for the mouse.
pub(super) fn draw(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let key = side_info::thread_key(app);
    let (toggle, buttons) = query::leaving(app).background().draw(
        f,
        area,
        Style::new().fg(t.dim),
        &key,
        fr.now().instant,
    );
    if toggle.is_some() {
        fr.bg_toggle = toggle;
    }
    fr.bg_buttons.extend(buttons);
}
