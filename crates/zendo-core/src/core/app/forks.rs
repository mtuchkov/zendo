//! The forks of the app: child zendo sessions of a thread, each in its own worktree, that the parent
//! knows and talks to (FORK, ADR 0033). The side chats component keeps their tabs and asks the
//! runtime what the disk and git say of their worktrees; the root goes on with the action that
//! waits for each answer (`pending`, `io`).
use super::{App, Ask, Commands, Item, Path, PathBuf, Question, SESSIONS, agent, session_key};
use crate::core::agent::{Msg as AgentMsg, Out as AgentOut};
use crate::core::app::side_chat::{keep_typed, say_in, sides_msg};
use crate::core::app::side_info::side_session;
use crate::core::app::{chat, cli, cmd, events, info, questions, side_chat};
use crate::core::shared::agent::{fork_id, fork_key, strip_fork};
use crate::text::session_ids as ids;
use io::Then;
use pending::{WaitMsg, WaitOut, Waiting};

#[path = "fork_io.rs"]
pub mod io;
#[path = "fork_pending.rs"]
pub mod pending;

/// `/fork <q>` or the action `chat.fork`: a fork of the active agent session; `q` as the user sent
/// it. The runtime tells the number of the fork (FORK-6, FORK-7, FORK-9, ASIDE-22).
pub(in crate::core) fn open_fork(app: &mut App, cmds: &mut Commands, q: Question, scope: String) {
    chat::ensure_agent(app, cmds);
    let s = side_session(app);
    let start = app
        .state
        .fork_numbers
        .get(&numbers_key(app, s))
        .copied()
        .unwrap_or(0);
    let Some(WaitOut::Asked(ticket)) = app.fork_waits.update(WaitMsg::Wait(Waiting::Number {
        parent: s,
        q,
        scope,
    })) else {
        return;
    };
    let asked = AgentMsg::side_ask_number(s, start, ticket);
    let outs = sides_msg(app, cmds, asked);
    // The agent group asks no number for a fork that cannot open, and tells why (FORK-9,
    // ASIDE-22): the fork waits no more, and what the user sent stays in the input.
    let Some(why) = outs.iter().find_map(|o| match o {
        AgentOut::SideRefused(why) => Some(*why),
        _ => None,
    }) else {
        return;
    };
    if let Some(WaitOut::Answered(Waiting::Number { q, .. })) =
        app.fork_waits.update(WaitMsg::Answered(ticket))
    {
        keep_typed(app, cmds, &q.shown);
    }
    info::flash(app, why);
}

/// The key of the numbers of the forks of agent session `s`: by agent command, so that each
/// profile counts its own (FORK-7).
fn numbers_key(app: &App, s: usize) -> String {
    format!("{}/{s}", app.cfg.threads_key())
}

/// The runtime told the number of the next fork of agent session `parent`: never one that an
/// earlier fork had, nor one whose worktree is there (FORK-7). The fork shows, and `q` goes to it.
fn number_told(
    app: &mut App,
    cmds: &mut Commands,
    parent: usize,
    n: Option<usize>,
    q: Question,
    scope: String,
) {
    // The user went to another session meanwhile: no fork, and no number used.
    if side_session(app) != parent {
        chat::input_of(app, cmds, AgentMsg::input_put_back(parent, q.shown));
        return info::flash(
            app,
            format!(
                "agent session {} was left before its fork was made: do it again",
                parent + 1
            ),
        );
    }
    let Some(n) = n else {
        keep_typed(app, cmds, &q.shown);
        return info::flash(
            app,
            format!(
                "this agent session made {} forks: no number is left",
                ids::FORKS
            ),
        );
    };
    let key = numbers_key(app, parent);
    app.state.fork_numbers.insert(key, n + 1);
    cmd::save_state(app, cmds);
    let attach = chat::take_attach(app, cmds);
    let opened = sides_msg(
        app,
        cmds,
        AgentMsg::side_open_fork(parent, ids::fork(parent, n), true),
    );
    chat::input(app, cmds, |n| AgentMsg::input_give_attach(n, attach));
    if !opened
        .iter()
        .any(|o| matches!(o, AgentOut::SideOpened { .. }))
    {
        keep_typed(app, cmds, &q.shown);
        return info::flash(app, "this agent session has 5 forks: close one first");
    }
    side_chat::show_tab(app, cmds);
    // The tab shows the history of its thread at once; the agent copies the session at the first
    // question, and the copy of the tab goes again then (FORK-1).
    let copy = AgentMsg::thread_copy(session_key(parent), fork_key(ids::fork(parent, n)));
    events::agent_msg(app, cmds, copy);
    let strip = |t: &str| strip_fork(t).unwrap_or_default().to_string();
    let (shown, text) = (strip(&q.shown), strip(&q.text));
    if !text.is_empty() {
        chat::ask_question(app, cmds, Question { shown, text, ..q }, scope);
    }
}

/// `/side <q>`, `/btw <q>` or `/fork <q>`: a side chat or a fork (ASIDE-7, FORK-6).
pub(in crate::core) fn open_tab(app: &mut App, cmds: &mut Commands, q: Question, scope: String) {
    if strip_fork(&q.text).is_some() {
        open_fork(app, cmds, q, scope)
    } else {
        side_chat::open_side(app, cmds, q, scope)
    }
}

/// The forks that were open come back as tabs, without showing (FORK-5).
pub(in crate::core) fn restore_forks(app: &mut App, cmds: &mut Commands) {
    let ids: Vec<usize> = app
        .state
        .threads
        .get(&app.cfg.threads_key())
        .into_iter()
        .flat_map(|m| m.keys())
        .filter_map(|k| fork_id(k))
        .collect();
    for id in ids {
        let parent = ids::fork_of(id).map_or(0, |(p, _)| p);
        sides_msg(app, cmds, AgentMsg::side_open_fork(parent, id, false));
    }
}

/// The fork that shows opens its session the first time, so that its tab shows its messages
/// (FORK-5).
pub(in crate::core) fn open_fork_session(app: &mut App, cmds: &mut Commands) {
    let key = info::key(app);
    if fork_id(&key).is_some() && app.state.session(&app.cfg.threads_key(), &key).is_some() {
        events::agent_msg(app, cmds, AgentMsg::thread_open(key));
    }
}

/// A notice for the thread of the parent of fork `id`; it goes with the next question of the user
/// there, and starts no turn (FORK-2, FORK-16).
pub(in crate::core) fn tell_parent(app: &mut App, cmds: &mut Commands, id: usize, what: &str) {
    let Some((parent, _)) = ids::fork_of(id) else {
        return;
    };
    let shown = ids::show(id);
    let text = format!(
        "from zendo · fork {shown}: {what} Its worktree is `.worktrees/{shown}`, its inbox `session:{shown}`."
    );
    sides_msg(app, cmds, AgentMsg::side_tell(parent, text));
}

/// The notices that wait for the thread `key` go with its question: in the text for the agent, and
/// as lines in the chat before the question (FORK-2).
pub(in crate::core) fn with_tells(
    app: &mut App,
    cmds: &mut Commands,
    key: &str,
    text: String,
) -> String {
    let Some(s) = (0..SESSIONS).find(|n| session_key(*n) == key) else {
        return text;
    };
    let tells = sides_msg(app, cmds, AgentMsg::side_take_tells(s))
        .into_iter()
        .find_map(|o| {
            if let AgentOut::SideTells(t) = o {
                Some(t)
            } else {
                None
            }
        })
        .unwrap_or_default();
    if tells.is_empty() {
        return text;
    }
    tells
        .iter()
        .for_each(|l| say_in(app, cmds, key, Item::Info(l.clone())));
    format!("{}\n\n{text}", tells.join("\n"))
}

/// A fork closes: its parent hears of it, its tab goes, and its worktree and branch stay; with
/// changes that are not committed, only at a second press (FORK-8, FORK-16, FORK-19).
pub(in crate::core) fn close_fork(app: &mut App, cmds: &mut Commands, key: &str) {
    let Some(id) = fork_id(key) else { return };
    if cli::fork_slot_running(app, id).is_some() {
        return info::flash(app, "this fork runs in its terminal: end it there first");
    }
    if !io::confirm_dirty(app, cmds, Then::CloseFork(key.to_string())) {
        return;
    }
    end_fork(app, cmds, key);
}

/// The fork of the tab `key` ends now, with no question: its parent hears of it, its tab goes, and
/// its worktree and branch stay (FORK-8, FORK-16, FORK-21).
pub(in crate::core) fn end_fork(app: &mut App, cmds: &mut Commands, key: &str) {
    let Some(id) = fork_id(key) else { return };
    app.state.take_session(&app.cfg.threads_key(), key);
    cmd::save_state(app, cmds);
    tell_parent(app, cmds, id, "closed; its worktree and its branch stay.");
    side_chat::close_side_key(app, cmds, key);
}

/// The forks of the parent `key` whose first question waited for the end of its turn go now: the
/// side chats tell which (FORK-13).
pub(in crate::core) fn forks_after_turn(app: &mut App, cmds: &mut Commands, key: &str) {
    let Some(s) = (0..SESSIONS).find(|n| session_key(*n) == key) else {
        return;
    };
    let outs = sides_msg(app, cmds, AgentMsg::side_turn_ended(s));
    let go = outs.into_iter().flat_map(|o| match o {
        AgentOut::SidesGo(keys) => keys,
        _ => Vec::new(),
    });
    for k in go.collect::<Vec<_>>() {
        side_chat::send_fork(app, cmds, &k);
    }
}

/// The turn of the thread `key` ended: each of its forks that asked nothing yet shows the thread as
/// it is now, with no half turn (FORK-1, FORK-13).
pub(in crate::core) fn copy_after_turn(app: &mut App, cmds: &mut Commands, key: &str) {
    let Some(s) = (0..SESSIONS).find(|n| session_key(*n) == key) else {
        return;
    };
    let threads_key = app.cfg.threads_key();
    let unasked = |k: &String| {
        let thread = app.agent.threads().get(k);
        thread.is_some_and(|t| t.session().is_none() && t.only_copy())
            && app.state.session(&threads_key, k).is_none()
    };
    let forks: Vec<String> = app
        .agent
        .side_tabs(s)
        .into_iter()
        .filter(|t| t.fork.is_some())
        .map(|t| t.key)
        .filter(unasked)
        .collect();
    for k in forks {
        events::agent_msg(app, cmds, AgentMsg::thread_copy(key.to_string(), k));
    }
}

/// The runtime told the number of the next fork: the action that waits for its ticket goes on
/// (TICKET-1, FORK-7).
pub(in crate::core) fn number_answered(
    app: &mut App,
    cmds: &mut Commands,
    n: Option<usize>,
    ticket: u64,
) {
    if let Some(WaitOut::Answered(Waiting::Number { parent, q, scope })) =
        app.fork_waits.update(WaitMsg::Answered(ticket))
    {
        number_told(app, cmds, parent, n, q, scope);
    }
}

/// The runtime told the first checkout with changes that are not committed: the action that waits
/// for its ticket goes on (TICKET-1, FORK-16).
pub(in crate::core) fn dirty_answered(
    app: &mut App,
    cmds: &mut Commands,
    dirty: Option<PathBuf>,
    ticket: u64,
) {
    if let Some(WaitOut::Answered(Waiting::Dirty(then))) =
        app.fork_waits.update(WaitMsg::Answered(ticket))
    {
        io::dirty_told(app, cmds, dirty, then);
    }
}

/// The edit of a fork goes outside its worktree: the user answers it (FORK-10, ASK-2).
pub(in crate::core) fn outside_asked(
    app: &mut App,
    cmds: &mut Commands,
    key: String,
    request: u64,
    title: String,
    choices: Vec<(String, String)>,
) {
    let text = format!("The fork asks for an edit outside its worktree: {title}");
    let q = agent::Question {
        field: "permission".into(),
        text,
        choices,
        many: false,
        other: None,
    };
    questions::on_question(app, cmds, key, Box::new(Ask::in_turn(request, vec![q])));
}

/// A question about the checkouts failed, and the status bar shows it: its action waits no more,
/// and the text that the user typed for it goes back into the input of its thread (FAIL-1,
/// TICKET-1).
pub(in crate::core) fn question_failed(app: &mut App, cmds: &mut Commands, ticket: u64) {
    match app.fork_waits.update(WaitMsg::Answered(ticket)) {
        Some(WaitOut::Answered(Waiting::Number { parent, q, .. })) => drop(chat::input_of(
            app,
            cmds,
            AgentMsg::input_put_back(parent, q.shown),
        )),
        Some(WaitOut::Answered(Waiting::Dirty(Then::Ask { key, q, .. }))) => {
            side_chat::input_of_key(app, cmds, &key, |n| AgentMsg::input_put_back(n, q.shown))
        }
        // A new thread by its key and the close of a fork hold no typed text, and `/clear` for
        // Claude Code stays in its input while zendo looks.
        Some(WaitOut::Answered(Waiting::Dirty(
            Then::NewThread { .. } | Then::CloseFork(_) | Then::CliClear { .. },
        )))
        | Some(WaitOut::Asked(_))
        | None => {}
    }
}

#[cfg(test)]
#[path = "forks_tests.rs"]
mod tests;
