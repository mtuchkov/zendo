//! The chip window of the chat input at the root: its messages with the commands of the runtime,
//! and its keys (CLAUDE-48 to CLAUDE-65). The chat tools under the input are in `tools`.
use super::{ALL_KEY, App, Commands, KeyCode, KeyEvent, NEW_KEY, Pass, Path, PathBuf, SESSIONS};
use crate::core::agent::chat_input::composer::window;
use crate::core::app::{events, info, side_info};
use crate::core::{agent, app, ui};

/// A message of the chip window of the chat input of session `session`: the agent group lifts
/// the open of the file of a chip as its command, and the root cancels an old open and shows a
/// line in the status bar (`events::agent_update`, `events::agent_said`; COMP-3, COMP-6).
pub(in crate::core) fn chip_msg(
    app: &mut App,
    cmds: &mut Commands,
    session: usize,
    msg: window::Msg,
) {
    events::agent_msg(app, cmds, agent::Msg::window(session, msg));
}

/// The keys while the chip window is open: the scroll keys and `esc`; the others do nothing. A
/// page is the rows of the window (CLAUDE-50, CLAUDE-51).
pub(in crate::core) fn key_chip_view(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::core::agent::chat_input::composer::window::Msg;
    use crate::core::app::ChipMove;
    use crate::keys::ChipAct;
    let page = chip_view_cells(app).1.max(1) as isize;
    let by = match app.keys.get::<ChipAct>(&k) {
        _ if k.code == KeyCode::Esc => {
            return chip_msg(app, cmds, side_info::input_slot(app), Msg::Close);
        }
        Some(ChipAct::Up) => ChipMove::Rows(-1),
        Some(ChipAct::Down) => ChipMove::Rows(1),
        Some(ChipAct::PageUp) => ChipMove::Rows(-page),
        Some(ChipAct::PageDown) => ChipMove::Rows(page),
        Some(ChipAct::Top) => ChipMove::Top,
        Some(ChipAct::Bottom) => ChipMove::Bottom,
        _ => return,
    };
    scroll_chip_view(app, cmds, by);
}

/// Move the scroll of the chip window, in rows of the width that it has on the screen
/// (CLAUDE-50).
pub(in crate::core) fn scroll_chip_view(app: &mut App, cmds: &mut Commands, by: app::ChipMove) {
    let width = chip_view_cells(app).0;
    chip_msg(
        app,
        cmds,
        side_info::input_slot(app),
        window::Msg::Scroll { by, width },
    );
}

/// The cells of the text of the chip window on the screen: its width and its height; the width of
/// the text column and 10 rows while it has no place.
fn chip_view_cells(app: &App) -> (usize, usize) {
    ui::chip_view_cells(app).unwrap_or((usize::from(info::column_width(app)), 10))
}

#[path = "tools_keys.rs"]
pub(in crate::core) mod tools;
