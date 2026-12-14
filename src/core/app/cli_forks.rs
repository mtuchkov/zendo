//! The terminals of the forks (FORK-20): a fork goes on in Claude Code or Codex in a slot of its
//! own, after the slots of the terminals, with the MCP server `zendo` of the fork.
use super::{App, Commands, SESSIONS, agent, session_key};

/// The key of the thread of slot `n` of the terminals: an agent session or a fork (FORK-20).
pub(crate) fn key_of_slot(app: &App, n: usize) -> String {
    if n < SESSIONS { session_key(n) } else { crate::core::side_chats::fork_key(app.agent.cli().zendo_id(n)) }
}

/// The slot of the terminal of the fork `zid`: its own, else a free one; never the slot that
/// waits for the end of a turn. None when all are taken.
pub(crate) fn fork_slot(app: &mut App, cmds: &mut Commands, zid: usize) -> Option<usize> {
    let held = app.agent.hold().map(|h| h.n());
    let outs = crate::core::app::events::agent_update(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::ForkSlot { zid, held }));
    outs.into_iter().find_map(|o| if let crate::core::agent::Out::TermIo(crate::core::terms_io::Out::ForkSlot(n)) = o { n } else { None })
}

/// Claude Code of a fork started or changed its session: the fork keeps the new one (FORK-5).
pub(crate) fn fork_cli_started(app: &mut App, cmds: &mut Commands, n: usize, id: String) {
    let key = key_of_slot(app, n);
    app.state.set_session(&app.cfg.threads_key(), &key, id.clone());
    crate::core::app::cmd::save_state(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Started { key, id, clear: false }));
}

/// The Claude Code session of slot `n` ended: zendo goes back, and opens the thread again, so the
/// chat shows what happened in Claude Code (SESSIONS-12, SESSIONS-13, FORK-20).
pub(crate) fn cli_ended(app: &mut App, cmds: &mut Commands, n: usize) {
    let key = key_of_slot(app, n);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(agent::Cmd::Forget { key: key.clone() })));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Remove(key.clone())));
    let shown = app.agent.view().shown() && crate::core::app::info::key(app) == key;
    match n < SESSIONS {
        true if shown => crate::core::app::chat::open_session(app, cmds),
        false if shown => crate::core::app::forks::open_fork_session(app, cmds),
        _ => {}
    }
    let who = crate::board::ids::show(app.agent.cli().zendo_id(n));
    crate::core::app::info::flash(app, format!("{} of {who} ended", crate::core::app::info::names(app).cli));
}
