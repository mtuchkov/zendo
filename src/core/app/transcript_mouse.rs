//! The mouse in the chat transcript: a drag selects its rows, also out of view, and a drag at the
//! edge of the pane scrolls it (PANES-50, PANES-52, ADR 0026).
use super::*;

/// A click in the transcript: the keys go there, with the cursor under the pointer; a drag
/// from here selects its rows (PANES-46, PANES-50).
pub(crate) fn click_rows(app: &mut App, cmds: &mut Commands, y: usize, h: usize, x: usize) {
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Click { y, h, x }));
    app.pointer.update(PointerMsg::InRows);
}

/// The wheel over the transcript: while it has the keys, its cursor goes along with the view, as
/// in read mode, so the view that follows the cursor scrolls on; else only the view scrolls
/// (PANES-14, PANES-59).
pub(crate) fn wheel_rows(app: &mut App, cmds: &mut Commands, up: bool, n: usize) {
    use crate::core::app::ViewMsg;
    let msg = if crate::core::ui::transcript_holds(app) { ViewMsg::Wheel { up, n } } else { ViewMsg::Scroll { up, n } };
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(msg));
}

/// The wheel during a drag in the transcript: the view scrolls, and the selection grows to the
/// char under the pointer in the rows that come, so that the release copies the selection that
/// shows (PANES-50, PANES-52). False when no drag in the transcript is under way; a press there
/// that selects nothing ends, and leaves no char selected for the cursor to grow from.
pub(crate) fn wheel_drag(app: &mut App, cmds: &mut Commands, up: bool, n: usize) -> bool {
    if !(app.pointer.view().rows() && app.pointer.view().dragging()) {
        return false;
    }
    let click = crate::core::app::link_open::link_click(app, ratatui::crossterm::event::KeyModifiers::NONE).is_some();
    if click || !crate::core::app::selection::selects(app) {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Unselect));
        return false;
    }
    let before = app.agent.view().transcript().cursor();
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Scroll { up, n }));
    drag_rows(app, cmds);
    // The text under the pointer moved: a ctrl at the end of the drag selects, it opens no link.
    // A view that cannot scroll moves no text: a drag of one char stays a click (LINK-9).
    if app.agent.view().transcript().cursor() != before {
        app.pointer.update(PointerMsg::Shifted);
    }
    true
}

/// A drag that started in the transcript: the selection grows to the char under the pointer,
/// or to the top or the bottom row of the view when the pointer is beyond it.
pub(crate) fn drag_rows(app: &mut App, cmds: &mut Commands) {
    let Some(s) = app.pointer.view().sel().filter(|_| app.pointer.view().rows()) else { return };
    let (x, y) = app.pointer.view().at();
    let dy = y.clamp(0, i32::from(s.rect.height.saturating_sub(1)));
    let drag = crate::core::app::ViewMsg::Drag { y: dy as usize, h: s.rect.height as usize, x: x.max(0) as usize, free: s.free };
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(drag));
}


