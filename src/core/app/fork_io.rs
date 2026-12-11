//! What the core asks the runtime about the checkouts of the forks, and the answers: the number of
//! a new fork whose worktree is not there (FORK-7), whether an edit of a fork stays in its worktree
//! (FORK-10), and whether a checkout has changes that are not committed (FORK-19, HISTORY-12). The
//! runtime looks at the disk and at git; the core decides.
use super::*;

/// A question about the checkouts of the forks.
#[derive(Clone, Debug)]
pub enum ForkAsk {
    /// The first number from `start` up whose worktree `.worktrees/<parent>-<n>` is not there,
    /// for the fork that `q` asks for in agent session `parent` (FORK-7).
    Number { parent: usize, start: usize, q: Question, scope: String },
    /// Which of the checkouts `dirs` has changes that are not committed, before `then`.
    Dirty { dirs: Vec<PathBuf>, then: Then },
    /// Whether an edit of a fork stays in its worktree (FORK-10).
    Edit(Box<ForkEdit>),
}

/// The answer of the runtime to a `ForkAsk`.
#[derive(Clone, Debug)]
pub enum Told {
    /// The number of the fork; none when no number is left.
    Number { parent: usize, n: Option<usize>, q: Question, scope: String },
    /// The first checkout that has changes that are not committed; none: no checkout has them.
    Dirty { dirty: Option<PathBuf>, then: Then },
    /// The edit goes outside the worktree of the fork, or it cannot be told.
    Edit { edit: Box<ForkEdit>, outside: bool },
}

/// What waits for the answer whether a checkout has changes that are not committed: the action,
/// with the agent session and the thread that it was for.
#[derive(Clone, Debug)]
pub enum Then {
    /// A new thread in the thread `key` of agent session `session` (HISTORY-12).
    NewThread { session: usize, key: String },
    /// `/new` or `/clear` in the chat of the thread `key` of agent session `session`: the question
    /// `q` (HISTORY-12).
    Ask { session: usize, key: String, q: Question, scope: String },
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
            Then::NewThread { session, .. } | Then::Ask { session, .. } | Then::CliClear { session, .. } => format!("new thread in {session}"),
            Then::CloseFork(key) => format!("close {key}"),
        }
    }

    /// The agent session and the thread that the action is for; none: a tab, which its key names.
    fn place(&self) -> Option<(usize, &str)> {
        match self {
            Then::NewThread { session, key } | Then::Ask { session, key, .. } | Then::CliClear { session, key } => Some((*session, key)),
            Then::CloseFork(_) => None,
        }
    }

    /// The checkouts that the action looks at: of the fork that closes, or of the zendo session
    /// whose thread ends and of each of its forks, which close with it (HISTORY-12, FORK-21).
    fn dirs(&self, app: &App) -> Vec<PathBuf> {
        match self {
            Then::CloseFork(key) => crate::core::side_chats::fork_id(key).map(|id| checkout_of(app, id)).into_iter().collect(),
            Then::NewThread { session, .. } | Then::Ask { session, .. } | Then::CliClear { session, .. } => {
                std::iter::once(*session).chain(forks_of(app, *session)).map(|id| checkout_of(app, id)).collect()
            }
        }
    }
}

/// A permission request of the agent of a fork, and the paths that it changes.
#[derive(Clone, Debug)]
pub struct ForkEdit {
    pub key: String,
    pub request: u64,
    pub title: String,
    pub choices: Vec<crate::agent::Choice>,
    /// The worktree of the fork.
    pub tree: PathBuf,
    /// The files of the edit, as the agent names them.
    pub paths: Vec<PathBuf>,
    /// An edit that names no file: it may go anywhere.
    pub blind: bool,
}

/// The checkout of zendo session `id`: the main checkout for session 0, else its worktree.
pub fn checkout_of(app: &App, id: usize) -> PathBuf {
    if id == 0 { app.cfg.root.clone() } else { app.cfg.root.join(".worktrees").join(crate::board::ids::show(id)) }
}

/// The zendo session ids of the open forks of agent session `s`.
pub fn forks_of(app: &App, s: usize) -> Vec<usize> {
    app.agent.sides().of(s).iter().filter_map(|x| x.fork()).collect()
}

/// True when `then` may go on now: the user did the same action again within a few seconds.
/// Else the runtime tells whether its checkouts have changes that are not committed, and the
/// action goes on at its answer, or waits for a second press (FORK-19, FORK-21, HISTORY-12). A
/// new thread does not start while a fork of its session runs in its terminal, as the fork does
/// not close then (FORK-20).
pub(crate) fn confirm_dirty(app: &mut App, cmds: &mut Commands, then: Then) -> bool {
    let running = then.place().and_then(|(s, _)| forks_of(app, s).into_iter().find(|id| crate::core::app::cli::fork_slot_running(app, *id).is_some()));
    if let Some(id) = running {
        if let Then::Ask { q, .. } = &then {
            crate::core::app::side_chat::keep_typed(app, cmds, &q.shown);
        }
        crate::core::app::info::flash(app, format!("fork {} runs in its terminal: end it there first", crate::board::ids::show(id)));
        return false;
    }
    let press = crate::core::side_chats::Msg::Press { what: then.what(), at: app.now.instant };
    if crate::core::app::side_chat::sides_msg(app, cmds, press).iter().any(|o| matches!(o, crate::core::side_chats::Out::Again)) {
        return true;
    }
    let dirs = then.dirs(app);
    cmds.push(Cmd::Forks(ForkAsk::Dirty { dirs, then }));
    false
}

/// The checkout of an action has changes that are not committed: the action waits for its second
/// press; else it goes on now, as a second press. An action whose thread no longer shows, as the
/// user went to another session or tab, does not go on: what the user typed goes back into the
/// input of its thread.
pub(crate) fn dirty_told(app: &mut App, cmds: &mut Commands, dirty: Option<PathBuf>, then: Then) {
    if let Some((session, key)) = then.place().filter(|(s, k)| crate::core::app::side_info::side_session(app) != *s || crate::core::app::info::key(app) != *k) {
        if let Then::Ask { q, .. } = &then {
            crate::core::app::side_chat::input_of_key(app, cmds, key, crate::core::app::ComposerMsg::PutBack(q.shown.clone()));
        }
        return crate::core::app::info::flash(app, format!("agent session {} was left while zendo looked at its checkout: do it again", session + 1));
    }
    let pressed = crate::core::side_chats::Msg::Pressed { what: then.what(), at: app.now.instant };
    crate::core::app::side_chat::sides_msg(app, cmds, pressed);
    if let Some(dir) = dirty {
        if let Then::Ask { q, .. } = &then {
            crate::core::app::side_chat::keep_typed(app, cmds, &q.shown);
        }
        let what = rel_or(app, &dir);
        let again = crate::core::side_chats::CONFIRM.as_secs();
        return crate::core::app::info::flash(app, format!("{what} has changes that are not committed: do it again within {again} s to go on"));
    }
    match then {
        Then::NewThread { key, .. } => crate::core::app::chat_keys::new_thread(app, cmds, key),
        Then::Ask { q, scope, .. } => crate::core::app::chat::ask_question(app, cmds, q, scope),
        Then::CloseFork(key) => crate::core::app::forks::close_fork(app, cmds, &key),
        Then::CliClear { .. } => crate::core::app::chat_keys::clear_in_cli(app, cmds),
    }
}

/// `dir` as the user knows it: relative to the repository, or the main checkout.
fn rel_or(app: &App, dir: &Path) -> String {
    match dir.strip_prefix(&app.cfg.root) {
        Ok(r) if !r.as_os_str().is_empty() => format!("`{}`", r.display()),
        _ => "the main checkout".into(),
    }
}
