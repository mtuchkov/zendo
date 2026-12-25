//! The actions of the root that wait for the look at their checkouts for changes that are not
//! committed (FORK-19, FORK-21, HISTORY-12): the side chats ask the runtime, and the action waits
//! by the ticket of the question (`pending`, TICKET-1). The runtime looks at the disk and at git;
//! the core decides.
use super::pending::{WaitMsg, WaitOut, Waiting};
use super::{App, Commands, Path, PathBuf, Question};
use crate::core::agent::Out as AgentOut;
use crate::core::agent::side_chats;
use crate::core::agent::side_chats::CONFIRM;
use crate::core::app::{ComposerMsg, chat, chat_keys, cli, forks, info, side_chat, side_info};
use crate::core::shared::agent::fork_id;
use crate::text::session_ids as ids;
use std::iter;

/// What waits for the answer whether a checkout has changes that are not committed: the action,
/// with the agent session and the thread that it was for.
#[derive(Clone, Debug)]
pub enum Then {
    /// A new thread in the thread `key` of agent session `session` (HISTORY-12).
    NewThread { session: usize, key: String },
    /// `/new` or `/clear` in the chat of the thread `key` of agent session `session`: the question
    /// `q` (HISTORY-12).
    Ask {
        session: usize,
        key: String,
        q: Question,
        scope: String,
    },
    /// Close the fork of the tab `key` (FORK-19).
    CloseFork(String),
    /// `/clear` in the chat of the thread `key` of agent session `session`, for Claude Code in its
    /// terminal (FORK-23).
    CliClear { session: usize, key: String },
}

impl Then {
    /// The action as a second press names it: a press of another action, or of the same action in
    /// another session, does not confirm it.
    pub fn what(&self) -> String {
        match self {
            Then::NewThread { session, .. }
            | Then::Ask { session, .. }
            | Then::CliClear { session, .. } => format!("new thread in {session}"),
            Then::CloseFork(key) => format!("close {key}"),
        }
    }

    /// The agent session and the thread that the action is for; none: a tab, which its key names.
    fn place(&self) -> Option<(usize, &str)> {
        match self {
            Then::NewThread { session, key }
            | Then::Ask { session, key, .. }
            | Then::CliClear { session, key } => Some((*session, key)),
            Then::CloseFork(_) => None,
        }
    }

    /// The checkouts that the action looks at: of the fork that closes, or of the zendo session
    /// whose thread ends and of each of its forks, which close with it (HISTORY-12, FORK-21).
    fn dirs(&self, app: &App) -> Vec<PathBuf> {
        match self {
            Then::CloseFork(key) => fork_id(key)
                .map(|id| checkout_of(app, id))
                .into_iter()
                .collect(),
            Then::NewThread { session, .. }
            | Then::Ask { session, .. }
            | Then::CliClear { session, .. } => iter::once(*session)
                .chain(forks_of(app, *session))
                .map(|id| checkout_of(app, id))
                .collect(),
        }
    }
}

/// The checkout of zendo session `id`: the main checkout for session 0, else its worktree.
pub fn checkout_of(app: &App, id: usize) -> PathBuf {
    if id == 0 {
        app.cfg.root.clone()
    } else {
        app.cfg.root.join(".worktrees").join(ids::show(id))
    }
}

/// The zendo session ids of the open forks of agent session `s`.
pub fn forks_of(app: &App, s: usize) -> Vec<usize> {
    app.agent
        .sides()
        .of(s)
        .iter()
        .filter_map(|x| x.fork())
        .collect()
}

/// True when `then` may go on now: the user did the same action again within a few seconds.
/// Else the runtime tells whether its checkouts have changes that are not committed, and the
/// action goes on at its answer, or waits for a second press (FORK-19, FORK-21, HISTORY-12). A
/// new thread does not start while a fork of its session runs in its terminal, as the fork does
/// not close then (FORK-20).
pub(in crate::core) fn confirm_dirty(app: &mut App, cmds: &mut Commands, then: Then) -> bool {
    let running = then.place().and_then(|(s, _)| {
        forks_of(app, s)
            .into_iter()
            .find(|id| cli::fork_slot_running(app, *id).is_some())
    });
    if let Some(id) = running {
        if let Then::Ask { q, .. } = &then {
            side_chat::keep_typed(app, cmds, &q.shown);
        }
        info::flash(
            app,
            format!(
                "fork {} runs in its terminal: end it there first",
                ids::show(id)
            ),
        );
        return false;
    }
    let press = side_chats::Msg::Press {
        what: then.what(),
        at: app.now.instant,
    };
    if side_chat::sides_msg(app, cmds, press)
        .iter()
        .any(|o| matches!(o, AgentOut::SideAgain))
    {
        return true;
    }
    let dirs = then.dirs(app);
    if let Some(WaitOut::Asked(ticket)) = app.fork_waits.update(WaitMsg::Wait(Waiting::Dirty(then)))
    {
        side_chat::sides_msg(app, cmds, side_chats::Msg::AskDirty { dirs, ticket });
    }
    false
}

/// The checkout of an action has changes that are not committed: the action waits for its second
/// press; else it goes on now, as a second press. An action whose thread no longer shows, as the
/// user went to another session or tab, does not go on: what the user typed goes back into the
/// input of its thread.
pub(in crate::core) fn dirty_told(
    app: &mut App,
    cmds: &mut Commands,
    dirty: Option<PathBuf>,
    then: Then,
) {
    if let Some((session, key)) = then
        .place()
        .filter(|(s, k)| side_info::side_session(app) != *s || info::key(app) != *k)
    {
        if let Then::Ask { q, .. } = &then {
            side_chat::input_of_key(app, cmds, key, ComposerMsg::PutBack(q.shown.clone()));
        }
        return info::flash(
            app,
            format!(
                "agent session {} was left while zendo looked at its checkout: do it again",
                session + 1
            ),
        );
    }
    let pressed = side_chats::Msg::Pressed {
        what: then.what(),
        at: app.now.instant,
    };
    side_chat::sides_msg(app, cmds, pressed);
    if let Some(dir) = dirty {
        if let Then::Ask { q, .. } = &then {
            side_chat::keep_typed(app, cmds, &q.shown);
        }
        let what = rel_or(app, &dir);
        let again = CONFIRM.as_secs();
        return info::flash(
            app,
            format!(
                "{what} has changes that are not committed: do it again within {again} s to go on"
            ),
        );
    }
    match then {
        Then::NewThread { key, .. } => chat_keys::new_thread(app, cmds, key),
        Then::Ask { q, scope, .. } => chat::ask_question(app, cmds, q, scope),
        Then::CloseFork(key) => forks::close_fork(app, cmds, &key),
        Then::CliClear { .. } => chat_keys::clear_in_cli(app, cmds),
    }
}

/// `dir` as the user knows it: relative to the repository, or the main checkout.
fn rel_or(app: &App, dir: &Path) -> String {
    match dir.strip_prefix(&app.cfg.root) {
        Ok(r) if !r.as_os_str().is_empty() => format!("`{}`", r.display()),
        _ => "the main checkout".into(),
    }
}
