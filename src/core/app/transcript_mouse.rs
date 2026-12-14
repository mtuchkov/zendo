//! The mouse in the chat transcript: a click places its cursor, the wheel scrolls it, also during
//! a drag that selects its rows (PANES-50, ADR 0026). The pointer tells the rows of a drag and the
//! drag at the edge of the pane (`core::pointer`, PANES-52).
use super::{App, Commands, PointerMsg};

/// A click in the transcript: the keys go there, with the cursor under the pointer; a drag
/// from here selects its rows (PANES-46, PANES-50).
pub(crate) fn click_rows(app: &mut App, cmds: &mut Commands, y: usize, h: usize, x: usize) {
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Click { y, h, x }));
    crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::InRows);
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
    if !crate::core::app::pointer::wheel_drags(app, cmds) {
        return false;
    }
    let before = app.agent.view().transcript().cursor();
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Scroll { up, n }));
    crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::ViewScrolled);
    // The text under the pointer moved: a ctrl at the end of the drag selects, it opens no link.
    // A view that cannot scroll moves no text: a drag of one char stays a click (LINK-9).
    if app.agent.view().transcript().cursor() != before {
        crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::Shifted);
    }
    true
}
