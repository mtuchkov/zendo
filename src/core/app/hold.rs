//! The waiting view in the app (docs/zendo/handoff.md): the parent maps its keys, stops the turn
//! with the agent, marks a turn that did not stop, and starts Claude Code (COMP-3, COMP-7).
use super::{App, Commands, KeyEvent, count};
use crate::core::hold::Msg as HoldMsg;
use crate::keys::Pane;

/// The waiting view is on the thread `key`.
pub(crate) fn holds(app: &App, key: &str) -> bool {
    app.agent.hold().is_some_and(|h| crate::core::app::cli::key_of_slot(app, h.n()) == key)
}

/// The text of the bottom line of the waiting view (HANDOFF-7, HANDOFF-8).
pub fn hold_line(app: &App) -> String {
    let cli = crate::core::app::info::names(app).cli;
    if app.agent.hold().is_some_and(|h| h.stopped().is_some()) {
        return format!("stopping the turn… {cli} starts when it ends");
    }
    let again = app.keys.key(Pane::Chat, "handoff").map(|k| format!(" · {k} again: stop the turn and continue in {cli}"));
    format!("{cli} starts when the turn ends{}", again.unwrap_or_default())
}

/// A key in the waiting view: `ctrl-o`, the leave key, the keys of the sessions and the terminal;
/// no other key goes anywhere (HANDOFF-4, HANDOFF-9, HANDOFF-10).
pub(crate) fn key_hold(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    if app.keys.get::<crate::keys::ChatAct>(&k) == Some(crate::keys::ChatAct::Handoff) {
        crate::core::app::count::did(app, cmds, Pane::Chat, "handoff");
        return crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Hold(HoldMsg::Again(app.now.instant)));
    }
    if app.keys.get::<crate::keys::SessionAct>(&k) == Some(crate::keys::SessionAct::Leave) {
        crate::core::app::count::did(app, cmds, Pane::Session, "leave");
        return crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Hold(HoldMsg::Leave));
    }
    let global = app.keys.get::<crate::keys::GlobalAct>(&k);
    if global.is_some_and(|a| a != crate::keys::GlobalAct::TerminalRun && count::session_action(a)) {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Hold(HoldMsg::Leave));
        crate::core::app::undo::on_key(app, cmds, k);
    }
}


