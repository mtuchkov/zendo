//! The forks of the app: child zendo sessions of a thread, each in its own worktree, that the parent
//! knows and talks to (FORK, ADR 0033). The side chats component keeps their tabs and asks the
//! runtime what the disk and git say of their worktrees; the root goes on with the action that
//! waits for each answer (`pending`, `io`).
use super::{App, Commands, Item, Path, PathBuf, Question, SESSIONS, agent, session_key};
use crate::board::ids;
use crate::core::agent::Msg as AgentMsg;
use crate::core::app::side_chat::{keep_typed, say_in, sides_msg};
use crate::core::app::side_info::side_session;
use crate::core::side_chats::{ForkEdit, MOST, Msg as SidesMsg, Out as SidesOut, fork_id};
use io::Then;
use pending::{WaitMsg, WaitOut, Waiting};

#[path = "fork_io.rs"]
pub mod io;
#[path = "fork_pending.rs"]
pub mod pending;

/// `/fork <q>` or the action `chat.fork`: a fork of the active agent session; `q` as the user sent
/// it. The runtime tells the number of the fork (FORK-6, FORK-7, FORK-9, ASIDE-22).
pub(crate) fn open_fork(app: &mut App, cmds: &mut Commands, q: Question, scope: String) {
    crate::core::app::chat::ensure_agent(app, cmds);
    let s = side_session(app);
    let why = match () {
        _ if app.agent.sides().shown(s).and_then(fork_id).is_some() => Some("a fork has no forks of its own"),
        _ if app.agent.cli().running(s) => Some("this thread runs in its terminal: make the fork when it is back in zendo"),
        _ if app.agent.link().can_fork() == Some(false) => Some("this agent cannot copy a session, so it has no forks"),
        _ if app.agent.sides().of(s).iter().filter(|x| x.fork().is_some()).count() >= MOST => Some("this agent session has 5 forks: close one first"),
        _ => None,
    };
    if let Some(why) = why {
        keep_typed(app, cmds, &q.shown);
        return crate::core::app::info::flash(app, why);
    }
    let start = app.state.fork_numbers.get(&numbers_key(app, s)).copied().unwrap_or(0);
    if let Some(WaitOut::Asked(ticket)) = app.fork_waits.update(WaitMsg::Wait(Waiting::Number { parent: s, q, scope })) {
        sides_msg(app, cmds, SidesMsg::AskNumber { parent: s, start, ticket });
    }
}

/// The key of the numbers of the forks of agent session `s`: by agent command, so that each
/// profile counts its own (FORK-7).
fn numbers_key(app: &App, s: usize) -> String {
    format!("{}/{s}", app.cfg.threads_key())
}

/// The runtime told the number of the next fork of agent session `parent`: never one that an
/// earlier fork had, nor one whose worktree is there (FORK-7). The fork shows, and `q` goes to it.
fn number_told(app: &mut App, cmds: &mut Commands, parent: usize, n: Option<usize>, q: Question, scope: String) {
    // The user went to another session meanwhile: no fork, and no number used.
    if side_session(app) != parent {
        crate::core::app::chat::input_of(app, cmds, parent, crate::core::app::ComposerMsg::PutBack(q.shown));
        return crate::core::app::info::flash(app, format!("agent session {} was left before its fork was made: do it again", parent + 1));
    }
    let Some(n) = n else {
        keep_typed(app, cmds, &q.shown);
        return crate::core::app::info::flash(app, format!("this agent session made {} forks: no number is left", ids::FORKS));
    };
    let key = numbers_key(app, parent);
    app.state.fork_numbers.insert(key, n + 1);
    crate::core::app::cmd::save_state(app, cmds);
    let attach = crate::core::app::chat::input(app, cmds, crate::core::app::ComposerMsg::TakeAttach);
    let attach = attach.into_iter().find_map(|o| if let crate::core::app::ComposerOut::Attach(v) = o { Some(v) } else { None }).unwrap_or_default();
    let opened = sides_msg(app, cmds, SidesMsg::OpenFork { session: parent, id: ids::fork(parent, n), show: true });
    crate::core::app::chat::input(app, cmds, crate::core::app::ComposerMsg::GiveAttach(attach));
    if !opened.iter().any(|o| matches!(o, SidesOut::Opened { .. })) {
        keep_typed(app, cmds, &q.shown);
        return crate::core::app::info::flash(app, "this agent session has 5 forks: close one first");
    }
    crate::core::app::side_chat::show_tab(app, cmds);
    let strip = |t: &str| crate::core::side_chats::strip_fork(t).unwrap_or_default().to_string();
    let (shown, text) = (strip(&q.shown), strip(&q.text));
    if !text.is_empty() {
        crate::core::app::chat::ask_question(app, cmds, Question { shown, text, ..q }, scope);
    }
}

/// `/side <q>`, `/btw <q>` or `/fork <q>`: a side chat or a fork (ASIDE-7, FORK-6).
pub(crate) fn open_tab(app: &mut App, cmds: &mut Commands, q: Question, scope: String) {
    if crate::core::side_chats::strip_fork(&q.text).is_some() { open_fork(app, cmds, q, scope) } else { crate::core::app::side_chat::open_side(app, cmds, q, scope) }
}

/// The forks that were open come back as tabs, without showing (FORK-5).
pub(crate) fn restore_forks(app: &mut App, cmds: &mut Commands) {
    let ids: Vec<usize> = app.state.threads.get(&app.cfg.threads_key()).into_iter().flat_map(|m| m.keys()).filter_map(|k| fork_id(k)).collect();
    for id in ids {
        let parent = ids::fork_of(id).map_or(0, |(p, _)| p);
        sides_msg(app, cmds, SidesMsg::OpenFork { session: parent, id, show: false });
    }
}

/// The fork that shows opens its session the first time, so that its tab shows its messages
/// (FORK-5).
pub(crate) fn open_fork_session(app: &mut App, cmds: &mut Commands) {
    let key = crate::core::app::info::key(app);
    if fork_id(&key).is_some() && app.state.session(&app.cfg.threads_key(), &key).is_some() {
        crate::core::app::events::agent_msg(app, cmds, AgentMsg::Transcript(crate::core::transcript::Msg::Open(key)));
    }
}

/// A notice for the thread of the parent of fork `id`; it goes with the next question of the user
/// there, and starts no turn (FORK-2, FORK-16).
pub(crate) fn tell_parent(app: &mut App, cmds: &mut Commands, id: usize, what: &str) {
    let Some((parent, _)) = ids::fork_of(id) else { return };
    let shown = ids::show(id);
    let text = format!("from zendo · fork {shown}: {what} Its worktree is `.worktrees/{shown}`, its inbox `session:{shown}`.");
    sides_msg(app, cmds, SidesMsg::Tell { session: parent, text });
}

/// The notices that wait for the thread `key` go with its question: in the text for the agent, and
/// as lines in the chat before the question (FORK-2).
pub(crate) fn with_tells(app: &mut App, cmds: &mut Commands, key: &str, text: String) -> String {
    let Some(s) = (0..SESSIONS).find(|n| session_key(*n) == key) else { return text };
    let tells = sides_msg(app, cmds, SidesMsg::TakeTells(s)).into_iter().find_map(|o| if let SidesOut::Tells(t) = o { Some(t) } else { None }).unwrap_or_default();
    if tells.is_empty() {
        return text;
    }
    tells.iter().for_each(|l| say_in(app, cmds, key, Item::Info(l.clone())));
    format!("{}\n\n{text}", tells.join("\n"))
}

/// A permission request of the agent of fork `id`: the runtime tells whether its edit stays in
/// the worktree of the fork (FORK-10). An edit that shows no file may go anywhere.
pub(crate) fn fork_permission(app: &mut App, cmds: &mut Commands, id: usize, e: (String, u64, String, String, Vec<crate::agent::DiffView>, Vec<crate::agent::Choice>)) {
    let (key, request, title, kind, diffs, choices) = e;
    let blind = diffs.is_empty() && matches!(kind.as_str(), "edit" | "delete" | "move");
    let paths = diffs.into_iter().map(|d| app.cfg.root.join(d.path)).collect();
    let tree = app.cfg.root.join(".worktrees").join(ids::show(id));
    sides_msg(app, cmds, SidesMsg::AskEdit(Box::new(ForkEdit { key, request, title, choices, tree, paths, blind })));
}

/// A fork closes: its parent hears of it, its tab goes, and its worktree and branch stay; with
/// changes that are not committed, only at a second press (FORK-8, FORK-16, FORK-19).
pub(crate) fn close_fork(app: &mut App, cmds: &mut Commands, key: &str) {
    let Some(id) = fork_id(key) else { return };
    if crate::core::app::cli::fork_slot_running(app, id).is_some() {
        return crate::core::app::info::flash(app, "this fork runs in its terminal: end it there first");
    }
    if !io::confirm_dirty(app, cmds, Then::CloseFork(key.to_string())) {
        return;
    }
    end_fork(app, cmds, key);
}

/// The fork of the tab `key` ends now, with no question: its parent hears of it, its tab goes, and
/// its worktree and branch stay (FORK-8, FORK-16, FORK-21).
pub(crate) fn end_fork(app: &mut App, cmds: &mut Commands, key: &str) {
    let Some(id) = fork_id(key) else { return };
    app.state.take_session(&app.cfg.threads_key(), key);
    crate::core::app::cmd::save_state(app, cmds);
    tell_parent(app, cmds, id, "closed; its worktree and its branch stay.");
    crate::core::app::side_chat::close_side_key(app, cmds, key);
}

/// The forks of the parent `key` whose first question waited for the end of its turn go now
/// (FORK-13).
pub(crate) fn forks_after_turn(app: &mut App, cmds: &mut Commands, key: &str) {
    let Some(s) = (0..SESSIONS).find(|n| session_key(*n) == key) else { return };
    let waiting: Vec<String> = app.agent.sides().of(s).iter().filter(|x| x.waits()).map(|x| x.key().to_string()).collect();
    for k in waiting {
        sides_msg(app, cmds, SidesMsg::Waits { key: k.clone(), waits: false });
        crate::core::app::side_chat::send_fork(app, cmds, &k);
    }
}

/// What the side chats tell of an answer about the checkouts of the forks: the action that waits
/// for its ticket goes on (TICKET-1), and the user answers an edit of a fork outside its worktree
/// (FORK-10, ASK-2). The callers of the side chats read their other outs (`side_chat::sides_msg`).
pub(crate) fn sides_said(app: &mut App, cmds: &mut Commands, out: SidesOut) {
    match out {
        SidesOut::Number { n, ticket } => {
            if let Some(WaitOut::Answered(Waiting::Number { parent, q, scope })) = app.fork_waits.update(WaitMsg::Answered(ticket)) {
                number_told(app, cmds, parent, n, q, scope);
            }
        }
        SidesOut::Dirty { dirty, ticket } => {
            if let Some(WaitOut::Answered(Waiting::Dirty(then))) = app.fork_waits.update(WaitMsg::Answered(ticket)) {
                io::dirty_told(app, cmds, dirty, then);
            }
        }
        SidesOut::Outside { key, request, title, choices } => {
            let text = format!("The fork asks for an edit outside its worktree: {title}");
            let q = agent::Question { field: "permission".into(), text, choices, many: false, other: None };
            crate::core::app::questions::on_question(app, cmds, key, request, vec![q]);
        }
        SidesOut::Failed { ticket } => question_failed(app, cmds, ticket),
        // The callers of the side chats read these (`side_chat::sides_msg`), and the agent group
        // takes `Ask` and `Allow` before the root hears them.
        SidesOut::Opened { .. } | SidesOut::Full | SidesOut::Closed { .. } | SidesOut::Tells(_) | SidesOut::Pending(_) | SidesOut::Boundary(_) | SidesOut::Refork(_) | SidesOut::Again | SidesOut::Ask(_) | SidesOut::Allow { .. } => {}
    }
}

/// A question about the checkouts failed, and the status bar shows it: its action waits no more,
/// and the text that the user typed for it goes back into the input of its thread (FAIL-1,
/// TICKET-1).
fn question_failed(app: &mut App, cmds: &mut Commands, ticket: u64) {
    use crate::core::app::ComposerMsg::PutBack;
    match app.fork_waits.update(WaitMsg::Answered(ticket)) {
        Some(WaitOut::Answered(Waiting::Number { parent, q, .. })) => drop(crate::core::app::chat::input_of(app, cmds, parent, PutBack(q.shown))),
        Some(WaitOut::Answered(Waiting::Dirty(Then::Ask { key, q, .. }))) => drop(crate::core::app::side_chat::input_of_key(app, cmds, &key, PutBack(q.shown))),
        // A new thread by its key and the close of a fork hold no typed text, and `/clear` for
        // Claude Code stays in its input while zendo looks.
        Some(WaitOut::Answered(Waiting::Dirty(Then::NewThread { .. } | Then::CloseFork(_) | Then::CliClear { .. }))) | Some(WaitOut::Asked(_)) | None => {}
    }
}

#[cfg(test)]
#[path = "forks_tests.rs"]
mod tests;
