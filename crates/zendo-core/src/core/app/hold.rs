//! The waiting view in the app (docs/zendo/handoff.md): the parent maps its keys, stops the turn
//! with the agent, marks a turn that did not stop, and starts Claude Code (COMP-3, COMP-7).
use super::{App, Commands, KeyEvent, count};
use crate::core::agent;
use crate::core::agent::hold::Msg as HoldMsg;
use crate::core::app::{cli, events, info, undo};
use crate::keys::{ChatAct, GlobalAct, Pane, SessionAct};

/// The waiting view is on the thread `key`.
pub(in crate::core) fn holds(app: &App, key: &str) -> bool {
    app.agent
        .hold()
        .is_some_and(|h| cli::key_of_slot(app, h.n()) == key)
}

/// The text of the bottom line of the waiting view (HANDOFF-7, HANDOFF-8).
pub fn hold_line(app: &App) -> String {
    let cli = info::names(app).cli;
    if app.agent.hold().is_some_and(|h| h.stopped().is_some()) {
        return format!("stopping the turn… {cli} starts when it ends");
    }
    let again = app
        .keys
        .key(Pane::Chat, "handoff")
        .map(|k| format!(" · {k} again: stop the turn and continue in {cli}"));
    format!(
        "{cli} starts when the turn ends{}",
        again.unwrap_or_default()
    )
}

/// A key in the waiting view: `ctrl-o`, the leave key, the keys of the sessions and the terminal;
/// no other key goes anywhere (HANDOFF-4, HANDOFF-9, HANDOFF-10).
pub(in crate::core) fn key_hold(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    if app.keys.get::<ChatAct>(&k) == Some(ChatAct::Handoff) {
        count::did(app, cmds, Pane::Chat, "handoff");
        return events::agent_msg(app, cmds, agent::Msg::Hold(HoldMsg::Again(app.now.instant)));
    }
    if app.keys.get::<SessionAct>(&k) == Some(SessionAct::Leave) {
        count::did(app, cmds, Pane::Session, "leave");
        return events::agent_msg(app, cmds, agent::Msg::Hold(HoldMsg::Leave));
    }
    let global = app.keys.get::<GlobalAct>(&k);
    if global.is_some_and(|a| a != GlobalAct::TerminalRun && count::session_action(a)) {
        events::agent_msg(app, cmds, agent::Msg::Hold(HoldMsg::Leave));
        undo::on_key(app, cmds, k);
    }
}
