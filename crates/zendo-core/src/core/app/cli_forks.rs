//! The slots of the terminals: the start of a program in a slot, its messages, and the terminals
//! of the forks (FORK-20): a fork goes on in Claude Code or Codex in a slot of its own, after the
//! slots of the terminals, with the MCP server `zendo` of the fork.
use super::{App, Commands, SESSIONS, agent, session_key, thread_of};
use crate::core::agent as core_agent;
use crate::core::agent::{terms_io, transcript};
use crate::core::app::work::names;
use crate::core::app::{chat, cmd, events, forks, info, side_chat};
use crate::core::shared::agent::{fork_id, fork_key};
use crate::core::shared::session;
use crate::core::shared::session::Message;
use crate::core::shared::session::agent as agent_slot;
use crate::text::session_ids as ids;

/// The key of the thread of slot `n` of the terminals: an agent session or a fork (FORK-20).
pub(in crate::core) fn key_of_slot(app: &App, n: usize) -> String {
    if n < SESSIONS {
        session_key(n)
    } else {
        fork_key(app.agent.zendo_id(n))
    }
}

/// The slot of the terminal of the fork `zid`: its own, else a free one; never the slot that
/// waits for the end of a turn. None when all are taken.
pub(in crate::core) fn fork_slot(app: &mut App, cmds: &mut Commands, zid: usize) -> Option<usize> {
    let held = app.agent.hold().map(|h| h.n());
    let outs = events::agent_update(
        app,
        cmds,
        core_agent::Msg::Terms(terms_io::Msg::ForkSlot { zid, held }),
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
pub(in crate::core) fn fork_cli_started(app: &mut App, cmds: &mut Commands, n: usize, id: String) {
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
pub(in crate::core) fn cli_ended(app: &mut App, cmds: &mut Commands, n: usize) {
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
    let who = ids::show(app.agent.zendo_id(n));
    info::flash(app, format!("{} of {who} ended", info::names(app).cli));
}

/// Start `cmd` in slot `n` on its thread, and show it.
pub(in crate::core) fn open_now(
    app: &mut App,
    cmds: &mut Commands,
    n: usize,
    prompt: Option<&str>,
    cmd: session::Command,
) {
    let Some(id) = thread_of(app, n) else { return };
    // The model counts the session as running at once; a start that fails comes back as a
    // message (`term_failed`).
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Terms(terms_io::Msg::Open {
            n,
            command: cmd,
            id,
            prompt: prompt.map(str::to_string),
            root: app.cfg.root.clone(),
        }),
    );
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Terms(terms_io::Msg::View(Some(n))),
    );
}

/// The program of slot `n` did not start: the terminals show none in its slot, and the status bar
/// says why (COMMAND-2, FAIL-1).
pub(in crate::core) fn term_failed(app: &mut App, n: usize, error: &str) {
    let what = if agent_slot(n) {
        info::handoff_cli(app).map_or_else(|| info::names(app).cli, |cmd| cmd.program)
    } else {
        "the shell".to_string()
    };
    info::flash(app, format!("could not start {what}: {error}"));
}

/// The slot of the terminal of the thread that the chat shows: of the fork that shows, else of the
/// agent session (FORK-20). A fork without a terminal has no slot that runs.
pub(in crate::core) fn active(app: &App) -> usize {
    match fork_id(&info::key(app)) {
        Some(zid) => fork_slot_running(app, zid).unwrap_or(usize::MAX),
        None => app.state.session.min(SESSIONS - 1),
    }
}

/// The slot of the terminal of the fork `zid` while it runs (FORK-20).
pub(in crate::core) fn fork_slot_running(app: &App, zid: usize) -> Option<usize> {
    app.agent.running_fork(zid)
}

/// A message of the Claude Code session of slot `n`: a Claude session started, so the names keep
/// it, and the fork or the thread of the slot takes it; any other message is for the thread of
/// the slot (CLIMSG-1, NAMES-4, FORK-22, ASIDE-24).
pub(in crate::core) fn cli_message(app: &mut App, cmds: &mut Commands, n: usize, message: Message) {
    match message {
        Message::Session { id, clear } if n < SESSIONS => {
            // `/clear` typed in Claude Code: the thread ends, and its side chats and forks with it
            // (FORK-22, ASIDE-24).
            if clear {
                side_chat::close_children_of(app, cmds, n);
            }
            names::claude_session_started(app, cmds, n, id, clear);
        }
        Message::Session { id, .. } => fork_cli_started(app, cmds, n, id),
        message => {
            let msg = transcript::Msg::Cli {
                key: key_of_slot(app, n),
                message,
            };
            events::agent_msg(app, cmds, core_agent::Msg::Transcript(msg));
        }
    }
}
