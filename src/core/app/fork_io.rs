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
    /// Whether the checkout `dir` has changes that are not committed, before `then`.
    Dirty { dir: PathBuf, then: Then },
    /// Whether an edit of a fork stays in its worktree (FORK-10).
    Edit(Box<ForkEdit>),
}

/// The answer of the runtime to a `ForkAsk`.
#[derive(Clone, Debug)]
pub enum Told {
    /// The number of the fork; none when no number is left.
    Number { parent: usize, n: Option<usize>, q: Question, scope: String },
    /// The checkout has changes that are not committed, or not.
    Dirty { dirty: bool, then: Then },
    /// The edit goes outside the worktree of the fork, or it cannot be told.
    Edit { edit: Box<ForkEdit>, outside: bool },
}

/// What waits for the answer whether a checkout has changes that are not committed.
#[derive(Clone, Debug)]
pub enum Then {
    /// A new thread in the thread `key` (HISTORY-12).
    NewThread(String),
    /// `/new` or `/clear` in the chat: the question `q` (HISTORY-12).
    Ask { q: Question, scope: String },
    /// Close the fork of the tab `key` (FORK-19).
    CloseFork(String),
}

impl Then {
    /// The action as a second press names it: a press of another action does not confirm it.
    pub fn what(&self) -> String {
        match self {
            Then::NewThread(_) | Then::Ask { .. } => "new thread".into(),
            Then::CloseFork(key) => format!("close {key}"),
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

/// True when `then` may go on now: the user did the same action again within a few seconds.
/// Else the runtime tells whether the checkout `dir` has changes that are not committed, and the
/// action goes on at its answer, or waits for a second press (FORK-19, HISTORY-12).
pub(crate) fn confirm_dirty(app: &mut App, cmds: &mut Commands, dir: PathBuf, then: Then) -> bool {
    let press = crate::core::side_chats::Msg::Press { what: then.what(), at: app.now.instant };
    if crate::core::app::side_chat::sides_msg(app, cmds, press).iter().any(|o| matches!(o, crate::core::side_chats::Out::Again)) {
        return true;
    }
    cmds.push(Cmd::Forks(ForkAsk::Dirty { dir, then }));
    false
}

/// The checkout of an action has changes that are not committed: the action waits for its second
/// press; else it goes on now, as a second press.
pub(crate) fn dirty_told(app: &mut App, cmds: &mut Commands, dirty: bool, then: Then) {
    let pressed = crate::core::side_chats::Msg::Pressed { what: then.what(), at: app.now.instant };
    crate::core::app::side_chat::sides_msg(app, cmds, pressed);
    if dirty {
        let dir = match &then {
            Then::CloseFork(key) => crate::core::side_chats::fork_id(key).map(|id| checkout_of(app, id)),
            _ => Some(checkout_of(app, crate::core::app::side_info::side_session(app))),
        };
        if let Then::Ask { q, .. } = &then {
            crate::core::app::side_chat::keep_typed(app, cmds, &q.shown);
        }
        let what = dir.map_or_else(|| "the main checkout".into(), |d| rel_or(app, &d));
        let again = crate::core::side_chats::CONFIRM.as_secs();
        return crate::core::app::info::flash(app, format!("{what} has changes that are not committed: do it again within {again} s to go on"));
    }
    match then {
        Then::NewThread(key) => crate::core::app::chat_keys::new_thread(app, cmds, key),
        Then::Ask { q, scope } => crate::core::app::chat::ask_question(app, cmds, q, scope),
        Then::CloseFork(key) => crate::core::app::forks::close_fork(app, cmds, &key),
    }
}

/// `dir` as the user knows it: relative to the repository, or the main checkout.
fn rel_or(app: &App, dir: &Path) -> String {
    match dir.strip_prefix(&app.cfg.root) {
        Ok(r) if !r.as_os_str().is_empty() => format!("`{}`", r.display()),
        _ => "the main checkout".into(),
    }
}
