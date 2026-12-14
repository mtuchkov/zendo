//! The chip window of the chat input at the root: its messages with the commands of the runtime,
//! and its keys (CLAUDE-48 to CLAUDE-65). The chat tools under the input are in `tools`.
use super::{ALL_KEY, App, Cmd, Commands, KeyCode, KeyEvent, NEW_KEY, Pass, Path, PathBuf, SESSIONS};

/// A message of the chip window of the chat input of session `session`: the runtime opens
/// the file of a chip, and a line goes to the status bar (COMP-3).
pub(crate) fn chip_msg(app: &mut App, cmds: &mut crate::core::app::Commands, session: usize, msg: crate::core::chat_input::window::Msg) {
    use crate::core::chat_input::window::Out;
    let outs = crate::core::app::events::agent_update(app, cmds, crate::core::agent::Msg::Window { session, msg });
    let outs: Vec<Out> = outs.into_iter().filter_map(|o| if let crate::core::agent::Out::Window { out, .. } = o { Some(out) } else { None }).collect();
    for out in outs {
        match out {
            Out::Fetch { ticket, label, path, image } => cmds.push(Cmd::OpenChip { session, ticket, label, path, image }),
            Out::Flash(text) => crate::core::app::info::flash(app, text),
            Out::Cancel(ticket) => cmds.push(Cmd::Cancel(crate::core::app::Task::Chip(session), ticket)),
        }
    }
}

/// The keys while the chip window is open: the scroll keys and `esc`; the others do nothing. A
/// page is the rows of the window (CLAUDE-50, CLAUDE-51).
pub(crate) fn key_chip_view(app: &mut App, cmds: &mut crate::core::app::Commands, k: KeyEvent) {
    use crate::core::chat_input::window::Msg;
    use crate::keys::ChipAct;
    use crate::core::app::ChipMove;
    let page = chip_view_cells(app).1.max(1) as isize;
    let by = match app.keys.get::<ChipAct>(&k) {
        _ if k.code == KeyCode::Esc => return chip_msg(app, cmds, crate::core::app::side_info::input_slot(app), Msg::Close),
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
pub(crate) fn scroll_chip_view(app: &mut App, cmds: &mut crate::core::app::Commands, by: crate::core::app::ChipMove) {
    let width = chip_view_cells(app).0;
    chip_msg(app, cmds, crate::core::app::side_info::input_slot(app), crate::core::chat_input::window::Msg::Scroll { by, width });
}

/// The cells of the text of the chip window on the screen: its width and its height; the width of
/// the text column and 10 rows while it has no place.
fn chip_view_cells(app: &App) -> (usize, usize) {
    crate::core::ui::chip_view_cells(app).unwrap_or((usize::from(crate::core::app::info::column_width(app)), 10))
}

#[path = "tools_keys.rs"]
pub(crate) mod tools;
