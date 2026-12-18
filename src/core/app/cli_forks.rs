//! The terminals of the forks (FORK-20): a fork goes on in Claude Code or Codex in a slot of its
//! own, after the slots of the terminals, with the MCP server `zendo` of the fork.
use super::{App, Commands, SESSIONS, agent, session_key};
use crate::core::app::{chat, cmd, events, forks, info};
use crate::core::shared::session::agent as agent_slot;
use crate::core::{agent as core_agent, side_chats, terms_io, transcript};
use crate::text::session_ids as ids;

/// The key of the thread of slot `n` of the terminals: an agent session or a fork (FORK-20).
pub(crate) fn key_of_slot(app: &App, n: usize) -> String {
    if n < SESSIONS {
        session_key(n)
    } else {
        side_chats::fork_key(app.agent.cli().zendo_id(n))
    }
}

/// The slot of the terminal of the fork `zid`: its own, else a free one; never the slot that
/// waits for the end of a turn. None when all are taken.
pub(crate) fn fork_slot(app: &mut App, cmds: &mut Commands, zid: usize) -> Option<usize> {
    let held = app.agent.hold().map(|h| h.n());
    let outs = events::agent_update(
        app,
        cmds,
        core_agent::Msg::TermIo(terms_io::Msg::ForkSlot { zid, held }),
    );
    outs.into_iter().find_map(|o| {
        if let core_agent::Out::ForkSlot(n) = o {
            n
        } else {
            None
        }
    })
}

/// Claude Code of a fork started or changed its session: the fork keeps the new one (FORK-5).
pub(crate) fn fork_cli_started(app: &mut App, cmds: &mut Commands, n: usize, id: String) {
    let key = key_of_slot(app, n);
    app.state
        .set_session(&app.cfg.threads_key(), &key, id.clone());
    cmd::save_state(app, cmds);
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Transcript(transcript::Msg::Started {
            key,
            id,
            clear: false,
        }),
    );
}

/// The Claude Code session of slot `n` ended: zendo goes back, and opens the thread again, so the
/// chat shows what happened in Claude Code (SESSIONS-12, SESSIONS-13, FORK-20). A terminal command
/// that ended is no session.
pub(crate) fn cli_ended(app: &mut App, cmds: &mut Commands, n: usize) {
    if !agent_slot(n) {
        return;
    }
    let key = key_of_slot(app, n);
    events::to_agent(app, cmds, agent::Cmd::Forget { key: key.clone() });
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Transcript(transcript::Msg::Remove(key.clone())),
    );
    let shown = app.agent.view().shown() && info::key(app) == key;
    match n < SESSIONS {
        true if shown => chat::open_session(app, cmds),
        false if shown => forks::open_fork_session(app, cmds),
        _ => {}
    }
    let who = ids::show(app.agent.cli().zendo_id(n));
    info::flash(app, format!("{} of {who} ended", info::names(app).cli));
}
