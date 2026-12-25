//! The chip window of the chat input at the root: the keys and the wheel go to it with the cells of
//! the window on the screen, and the window decides (CLAUDE-48 to CLAUDE-65). The chat tools under
//! the input are in `tools`.
use super::{ALL_KEY, App, Commands, KeyCode, KeyEvent, NEW_KEY, Pass, Path, PathBuf, SESSIONS};
use crate::core::app::{events, info, side_info};
use crate::core::{agent, ui};

/// The keys while the chip window is open: `esc` closes it, and the window decides the scroll keys,
/// with a page of the rows of the window and its width (CLAUDE-50, CLAUDE-51).
pub(in crate::core) fn key_chip_view(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::ChipAct;
    let slot = side_info::input_slot(app);
    if k.code == KeyCode::Esc {
        return events::agent_msg(app, cmds, agent::Msg::chip_close(slot));
    }
    let (width, page) = chip_view_cells(app);
    let act = app.keys.get::<ChipAct>(&k);
    events::agent_msg(app, cmds, agent::Msg::chip_key(slot, act, page, width));
}

/// The wheel moves the scroll of the chip window by `rows` rows of the width that it has on the
/// screen (CLAUDE-50).
pub(in crate::core) fn scroll_chip_view(app: &mut App, cmds: &mut Commands, rows: isize) {
    let width = chip_view_cells(app).0;
    let slot = side_info::input_slot(app);
    events::agent_msg(app, cmds, agent::Msg::chip_scroll(slot, rows, width));
}

/// The cells of the text of the chip window on the screen: its width and its height; the width of
/// the text column and 10 rows while it has no place.
fn chip_view_cells(app: &App) -> (usize, usize) {
    ui::chip_view_cells(app).unwrap_or((usize::from(info::column_width(app)), 10))
}

#[path = "tools_keys.rs"]
pub(in crate::core) mod tools;
