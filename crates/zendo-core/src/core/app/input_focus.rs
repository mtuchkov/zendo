//! The focus of the panes: which pane takes the keys.
use crate::core::agent;
use crate::core::app::{App, Commands, Focus, ViewMsg, events, fit};

/// The draw: the focus stays on a pane that is on the screen, left to right in `panes`.
pub(in crate::core) fn keep_focus_in(app: &mut App, panes: &[Focus]) {
    if !panes.contains(&app.focus) {
        app.focus = panes[0];
    }
}

/// The focus goes to `pane`, as a click moves it: in the chat the keys go to the input (PANES-46).
pub(in crate::core) fn focus_on(app: &mut App, cmds: &mut Commands, pane: Focus) {
    app.focus = pane;
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Focus(false)));
}

/// Tab: the next pane on screen.
pub(in crate::core) fn next_pane(app: &mut App) {
    let visible = fit::visible(app);
    if visible.len() < 2 {
        return;
    }
    let i = visible.iter().position(|f| *f == app.focus).unwrap_or(0);
    app.focus = visible[(i + 1) % visible.len()];
}
