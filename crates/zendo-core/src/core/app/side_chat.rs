//! The side chats of the app: open one, fork its thread at its first question, show and close it
//! (ASIDE-1 to ASIDE-24, ADR 0032). The side chats component keeps the tabs; the root asks the
//! agent for the forks and moves the questions between the inputs and the threads.
use super::{App, Commands, Focus, Item, Outgoing, Question, agent, session_key};
use crate::core::agent::{Msg as AgentMsg, Out as AgentOut};
use crate::core::app::side_info::{side_session, slot_of_key, thread_key};
use crate::core::app::{chat, events, forks, info};
use crate::core::shared::agent::MOST_TABS;
use crate::core::shared::agent::{fork_id, is_side, strip_side};

/// A message of the side chats, which the agent group takes as any message of it
/// (`events::agent_update`); their outs come back to the caller. A named seam: it keeps each call
/// of the root that tells the tabs of the second row readable as one.
pub(super) fn sides_msg(app: &mut App, cmds: &mut Commands, msg: AgentMsg) -> Vec<AgentOut> {
    events::agent_update(app, cmds, msg)
}

/// An item in the thread `key`.
pub(super) fn say_in(app: &mut App, cmds: &mut Commands, key: &str, item: Item) {
    events::agent_msg(app, cmds, AgentMsg::thread_item(key.to_string(), item));
}

/// A message of the chat input of the thread `key`: of its tab, or of its agent session; `msg`
/// builds it for that slot with a constructor of the agent group.
pub(super) fn input_of_key(
    app: &mut App,
    cmds: &mut Commands,
    key: &str,
    msg: impl FnOnce(usize) -> AgentMsg,
) {
    let slot = slot_of_key(app, key);
    chat::input_of(app, cmds, msg(slot));
}

/// Open a side chat of the active agent session for `q`, `/side <question>` as the user sent it,
/// or nothing; the question goes to the side chat (ASIDE-6, ASIDE-7, ASIDE-8, ASIDE-22).
pub(super) fn open_side(app: &mut App, cmds: &mut Commands, q: Question, scope: String) {
    chat::ensure_agent(app, cmds);
    // The files and images of the question go with it into the side chat.
    let attach = chat::take_attach(app, cmds);
    let opened = sides_msg(app, cmds, AgentMsg::side_open(side_session(app)));
    chat::input(app, cmds, |n| AgentMsg::input_give_attach(n, attach));
    // The agent group opens none for an agent that copies no session, and says why (ASIDE-6).
    let refused = opened.iter().find_map(|o| match o {
        AgentOut::SideRefused(why) => Some(*why),
        _ => None,
    });
    if let Some(why) = refused {
        keep_typed(app, cmds, &q.shown);
        let thread = thread_key(app);
        return say_in(app, cmds, &thread, Item::Error(why.into()));
    }
    if !opened
        .iter()
        .any(|o| matches!(o, AgentOut::SideOpened { .. }))
    {
        keep_typed(app, cmds, &q.shown);
        return info::flash(
            app,
            format!(
                "this agent session has {} side chats: close one first",
                MOST_TABS
            ),
        );
    }
    show_tab(app, cmds);
    let strip = |s: &str| strip_side(s).unwrap_or_default().to_string();
    let (shown, text) = (strip(&q.shown), strip(&q.text));
    if !text.is_empty() {
        chat::ask_question(app, cmds, Question { shown, text, ..q }, scope);
    }
}

/// A side chat or a fork that does not open leaves what the user sent in the input that shows.
pub(super) fn keep_typed(app: &mut App, cmds: &mut Commands, typed: &str) {
    if !typed.is_empty() {
        chat::input(app, cmds, |n| {
            AgentMsg::input_put_back(n, typed.to_string())
        });
    }
}

/// Close the tab `key` and end its fork; its input goes with it.
pub(super) fn close_side_key(app: &mut App, cmds: &mut Commands, key: &str) {
    events::to_agent(
        app,
        cmds,
        agent::Cmd::Forget {
            key: key.to_string(),
        },
    );
    events::agent_msg(app, cmds, AgentMsg::thread_remove(key.to_string()));
    sides_msg(app, cmds, AgentMsg::side_close(key.to_string()));
}

/// The first question of a side chat or a fork: the fork of its thread first, at once, also while
/// the thread answers (ASIDE-1, FORK-1, FORK-13). A thread without a session has nothing to fork,
/// and the question goes back into the input.
pub(super) fn fork_side(app: &mut App, cmds: &mut Commands, key: String, out: Outgoing) {
    let Some(s) = app.agent.side_session(&key) else {
        return;
    };
    let parent = session_key(s);
    if app
        .agent
        .threads()
        .get(&parent)
        .is_none_or(|t| t.session().is_none())
        && app.state.session(&app.cfg.threads_key(), &parent).is_none()
    {
        input_of_key(app, cmds, &key, |n| {
            AgentMsg::input_put_back(n, out.question)
        });
        return say_in(
            app,
            cmds,
            &key,
            Item::Error("the thread has no messages yet, so there is nothing to fork".into()),
        );
    }
    events::agent_msg(app, cmds, AgentMsg::thread_hold(key.clone(), out.clone()));
    sides_msg(
        app,
        cmds,
        AgentMsg::side_forking(key.clone(), Box::new(out)),
    );
    // A fork went to the agent when its tab opened: its question waits for its session (FORK-13).
    if !app.agent.side_fork_asked(&key) {
        send_fork(app, cmds, &key);
    }
}

/// Fork the session of the thread of the tab `key`: a side chat read-only with the MCP servers of
/// its thread, a fork with its own (ADR 0032, ADR 0033).
pub(super) fn send_fork(app: &mut App, cmds: &mut Commands, key: &str) {
    let Some(parent) = app.agent.side_session(key).map(session_key) else {
        return;
    };
    let refork = sides_msg(app, cmds, AgentMsg::side_take_refork(key.to_string()))
        .into_iter()
        .find_map(|o| match o {
            AgentOut::SideRefork(from) => Some(from),
            _ => None,
        });
    // A side chat whose agent stopped forks its own session again: its copy ends with a text of
    // its own thread (ASIDE-24, FORK-25).
    let copied = if refork.is_some() {
        key
    } else {
        parent.as_str()
    };
    let thread = app.agent.threads().get(copied);
    let last = thread.map(|t| t.sent_last()).unwrap_or_default();
    let from = refork
        .or_else(|| {
            app.agent
                .threads()
                .get(&parent)
                .and_then(|t| t.session().map(String::from))
        })
        .or_else(|| app.state.session(&app.cfg.threads_key(), &parent));
    let Some(from) = from else { return };
    let fork = fork_id(key).is_some();
    if fork {
        // The agent copies the session without its messages: the tab shows the history of its
        // thread as the agent forks it now, in the place of the one that it showed (FORK-24).
        let (from, to) = (parent.clone(), key.to_string());
        events::agent_msg(app, cmds, AgentMsg::thread_share(from, to));
    }
    // The side chats keep the ticket of the ask, the session that it copies and the texts that the
    // thread sent last: only that copy opens (TICKET-1, FORK-25).
    let servers_of = if fork { key.to_string() } else { parent };
    let ask = AgentMsg::side_ask_fork(key.to_string(), from, servers_of, !fork, last);
    events::agent_msg(app, cmds, ask);
}

/// The fork of a side chat or a fork is there: its first question goes with the boundary, and the
/// parent of a fork hears of it (ASIDE-3, FORK-2, FORK-11).
pub(super) fn side_forked(app: &mut App, cmds: &mut Commands, key: &str) {
    let asked = app.agent.side_fork_asked(key);
    let Some(out) = take_pending(app, cmds, key) else {
        // A fork made with no question starts now; its parent hears of it (FORK-2, FORK-13).
        if let Some(id) = fork_id(key).filter(|_| asked) {
            forks::tell_parent(app, cmds, id, "started with no question yet.");
        }
        return;
    };
    if let Some(id) = fork_id(key) {
        forks::tell_parent(
            app,
            cmds,
            id,
            &format!("started with the question: {}", out.question),
        );
    }
    let text = bounded(app, cmds, key, out.text);
    // The question goes with its boundary: a copy of the session of the tab ends with it (FORK-25).
    events::agent_msg(
        app,
        cmds,
        AgentMsg::thread_said(key.to_string(), text.clone()),
    );
    let cmd = agent::Cmd::Prompt {
        key: key.to_string(),
        known: None,
        text,
        attach: out.attach,
        reads: out.reads,
    };
    events::to_agent(app, cmds, cmd);
}

/// The first question of the tab `key`, while its fork is made; it leaves the tab.
fn take_pending(app: &mut App, cmds: &mut Commands, key: &str) -> Option<Outgoing> {
    sides_msg(app, cmds, AgentMsg::side_take_pending(key.to_string()))
        .into_iter()
        .find_map(|o| match o {
            AgentOut::SidePending(out) => Some(*out),
            _ => None,
        })
}

/// The text of a question to the thread `key`: with the boundary when it is the first one that the
/// fork of a side chat or a fork gets (ASIDE-3, FORK-11), and with the notices of the forks for the
/// thread of an agent session (FORK-2).
pub(super) fn bounded(app: &mut App, cmds: &mut Commands, key: &str, text: String) -> String {
    let text = forks::with_tells(app, cmds, key, text);
    let boundary = sides_msg(app, cmds, AgentMsg::side_bound(key.to_string()))
        .into_iter()
        .find_map(|o| match o {
            AgentOut::SideBoundary(b) => Some(b),
            _ => None,
        });
    match boundary {
        Some(b) => format!("{b}\n\n{text}"),
        None => text,
    }
}

/// The first question of a tab leaves its thread, which waits no more: its text, then the
/// questions that waited behind it, in the order of the user; none when the fork was not being
/// made.
fn unsend_side(app: &mut App, cmds: &mut Commands, key: &str) -> Option<String> {
    let out = take_pending(app, cmds, key)?;
    let msg = AgentMsg::thread_unsend(key.to_string(), out.question);
    let outs = events::agent_update(app, cmds, msg);
    outs.into_iter().find_map(|o| match o {
        AgentOut::Unsent { parts, .. } => Some(parts.join("\n")),
        _ => None,
    })
}

/// The fork of a tab failed: its questions go back into its input (ASIDE-18).
pub(super) fn side_failed(app: &mut App, cmds: &mut Commands, key: &str) {
    if let Some(text) = unsend_side(app, cmds, key) {
        input_of_key(app, cmds, key, |n| AgentMsg::input_put_back(n, text));
    }
}

#[path = "side_chat_keys.rs"]
mod keys;
pub(super) use keys::{
    click_side_tab, close_children_of, close_side, may_start_thread, show_tab, side_refuses,
    step_tab,
};
