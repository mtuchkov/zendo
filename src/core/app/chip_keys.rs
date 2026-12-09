//! The chip window of the chat input at the root: its messages with the commands of the runtime,
//! the line of the open document above the input, and its keys (CLAUDE-48 to CLAUDE-65).
use super::*;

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

/// The line of the open document: Some(true) for `[x]`, Some(false) for `[ ]`, None for no line.
pub fn doc_line(app: &App, pass: Pass) -> Option<bool> {
    let (id, stamp) = doc_id(app, pass)?;
    Some(crate::core::app::info::composer(app).doc_selected(&id, stamp))
}

/// The open document of the question, for the chip window: a click on its line, or a check
/// after a message (CLAUDE-55, CLAUDE-56).
pub(crate) fn doc_msg(app: &mut App, cmds: &mut crate::core::app::Commands, toggle: bool) {
    use crate::core::chat_input::window::Msg;
    if let Some((id, stamp)) = doc_id(app, Pass::Front) {
        chip_msg(app, cmds, crate::core::app::side_info::input_slot(app), if toggle { Msg::ToggleDoc { id, stamp } } else { Msg::SyncDoc { id, stamp } });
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

/// The open document of the question and the stamp of its text; None when the line of the
/// open document does not show: all notes, a slash command, no document (CLAUDE-54).
fn doc_id(app: &App, pass: Pass) -> Option<(String, u64)> {
    let scope = crate::core::app::info::scope(app, pass);
    if scope == ALL_KEY || crate::core::app::info::composer(app).input().text().starts_with('/') {
        return None;
    }
    if scope == NEW_KEY {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        app.docs.writer().seen(pass).editor().lines.hash(&mut h);
        return Some((NEW_KEY.to_string(), h.finish()));
    }
    // The stamp is of the text of the model: it changes when the file changes.
    let p = app.docs.files().current().map(|p| crate::core::app::version::session_path(app, p))?;
    let stamp = crate::core::app::composer::chip_view::text_stamp(app.docs.files().body_of(&p)?);
    Some((p.display().to_string(), stamp))
}
