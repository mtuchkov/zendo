//! The side chats of the app: open one, fork its thread at its first question, show and close it
//! (ASIDE-1 to ASIDE-24, ADR 0032). The side chats component keeps the tabs; the root asks the
//! agent for the forks and moves the questions between the inputs and the threads.
use super::{App, Commands, Focus, Item, Outgoing, Question, SESSIONS, agent, chips, composer, session_key};
use crate::core::agent::{Msg as AgentMsg, Out as AgentOut};
use crate::core::app::side_info::{side_session, slot_of_key, thread_key};
use crate::core::side_chats::{Msg as SidesMsg, Out as SidesOut, fork_id, is_side};
use crate::core::transcript::{Msg as TMsg, Out as TOut};
use crate::agent::Attachment;
use crate::core::side_chats;
use crate::core::app::{ComposerMsg, ComposerOut, LinkMsg, ViewMsg, chat, events, forks, info};

/// A message of the side chats; their outs come back to the caller.
pub(crate) fn sides_msg(app: &mut App, cmds: &mut Commands, msg: SidesMsg) -> Vec<SidesOut> {
    let outs = events::agent_update(app, cmds, AgentMsg::Sides(msg));
    outs.into_iter().filter_map(|o| if let AgentOut::Sides(o) = o { Some(o) } else { None }).collect()
}

/// An item in the thread `key`.
pub(crate) fn say_in(app: &mut App, cmds: &mut Commands, key: &str, item: Item) {
    let now = app.now.instant;
    events::agent_msg(app, cmds, AgentMsg::Transcript(TMsg::Item { key: key.to_string(), item, now }));
}

/// A message of the chat input of the thread `key`: of its tab, or of its agent session.
pub(crate) fn input_of_key(app: &mut App, cmds: &mut Commands, key: &str, msg: ComposerMsg) -> Vec<ComposerOut> {
    let slot = slot_of_key(app, key);
    chat::input_of(app, cmds, slot, msg)
}

/// The files and images of the input that shows, which go with a question into a new tab.
fn take_attach(app: &mut App, cmds: &mut Commands) -> Vec<Attachment> {
    let outs = chat::input(app, cmds, ComposerMsg::TakeAttach);
    outs.into_iter().find_map(|o| if let ComposerOut::Attach(v) = o { Some(v) } else { None }).unwrap_or_default()
}

/// Open a side chat of the active agent session for `q`, `/side <question>` as the user sent it,
/// or nothing; the question goes to the side chat (ASIDE-6, ASIDE-7, ASIDE-8, ASIDE-22).
pub(crate) fn open_side(app: &mut App, cmds: &mut Commands, q: Question, scope: String) {
    chat::ensure_agent(app, cmds);
    if app.agent.link().can_fork() == Some(false) {
        keep_typed(app, cmds, &q.shown);
        let thread = thread_key(app);
        return say_in(app, cmds, &thread, Item::Error("this agent cannot copy a session, so it has no side chats".into()));
    }
    // The files and images of the question go with it into the side chat.
    let attach = take_attach(app, cmds);
    let opened = sides_msg(app, cmds, SidesMsg::Open { session: side_session(app) });
    chat::input(app, cmds, ComposerMsg::GiveAttach(attach));
    if !opened.iter().any(|o| matches!(o, SidesOut::Opened { .. })) {
        keep_typed(app, cmds, &q.shown);
        return info::flash(app, format!("this agent session has {} side chats: close one first", side_chats::MOST));
    }
    show_tab(app, cmds);
    let strip = |s: &str| side_chats::strip_side(s).unwrap_or_default().to_string();
    let (shown, text) = (strip(&q.shown), strip(&q.text));
    if !text.is_empty() {
        chat::ask_question(app, cmds, Question { shown, text, ..q }, scope);
    }
}

/// The chat shows the tab that just opened, with the keys in its input.
pub(crate) fn show_tab(app: &mut App, cmds: &mut Commands) {
    events::agent_msg(app, cmds, AgentMsg::View(ViewMsg::Show));
    app.focus = Focus::Claude;
}

/// A side chat or a fork that does not open leaves what the user sent in the input that shows.
pub(crate) fn keep_typed(app: &mut App, cmds: &mut Commands, typed: &str) {
    if !typed.is_empty() {
        chat::input(app, cmds, ComposerMsg::PutBack(typed.to_string()));
    }
}

/// Close the tab that shows; the thread shows again (ASIDE-4, ASIDE-19).
pub(crate) fn close_side(app: &mut App, cmds: &mut Commands) {
    let Some(key) = app.agent.sides().shown(side_session(app)).map(str::to_string) else { return };
    close_tab(app, cmds, &key);
}

/// Close the tab `key`: a fork as a fork (FORK-8), a side chat as a side chat (ASIDE-4).
pub(crate) fn close_tab(app: &mut App, cmds: &mut Commands, key: &str) {
    if fork_id(key).is_some() { forks::close_fork(app, cmds, key) } else { close_side_key(app, cmds, key) }
}

/// Close the tab `key` and end its fork; its input goes with it.
pub(crate) fn close_side_key(app: &mut App, cmds: &mut Commands, key: &str) {
    events::agent_msg(app, cmds, AgentMsg::Link(LinkMsg::Send(agent::Cmd::Forget { key: key.to_string() })));
    events::agent_msg(app, cmds, AgentMsg::Transcript(TMsg::Remove(key.to_string())));
    sides_msg(app, cmds, SidesMsg::Close(key.to_string()));
}

/// The first question of a side chat or a fork: the fork of its thread first (ASIDE-1, FORK-1). A
/// thread without a session has nothing to fork, and the question goes back into the input. A fork
/// waits for the end of the turn of the thread (FORK-13).
pub(crate) fn fork_side(app: &mut App, cmds: &mut Commands, key: String, out: Outgoing) {
    let Some(s) = app.agent.sides().session_of(&key) else { return };
    let parent = session_key(s);
    if app.agent.threads().get(&parent).is_none_or(|t| t.session.is_none()) && app.state.session(&app.cfg.threads_key(), &parent).is_none() {
        input_of_key(app, cmds, &key, ComposerMsg::PutBack(out.question));
        return say_in(app, cmds, &key, Item::Error("the thread has no messages yet, so there is nothing to fork".into()));
    }
    let now = app.now.instant;
    events::agent_msg(app, cmds, AgentMsg::Transcript(TMsg::Hold { key: key.clone(), out: out.clone(), now }));
    let waits = fork_id(&key).is_some() && app.agent.threads().get(&parent).is_some_and(|t| t.busy.is_some());
    if waits {
        say_in(app, cmds, &key, Item::Info("the fork waits for the end of the turn of the thread".into()));
    }
    sides_msg(app, cmds, SidesMsg::Forking { key: key.clone(), out: Box::new(out), waits });
    if !waits {
        send_fork(app, cmds, &key);
    }
}

/// Fork the session of the thread of the tab `key`: a side chat read-only with the MCP servers of
/// its thread, a fork with its own (ADR 0032, ADR 0033).
pub(crate) fn send_fork(app: &mut App, cmds: &mut Commands, key: &str) {
    let Some(parent) = app.agent.sides().session_of(key).map(session_key) else { return };
    let refork = sides_msg(app, cmds, SidesMsg::TakeRefork(key.to_string())).into_iter().find_map(|o| if let SidesOut::Refork(from) = o { Some(from) } else { None });
    let from = refork.or_else(|| app.agent.threads().get(&parent).and_then(|t| t.session.clone())).or_else(|| app.state.session(&app.cfg.threads_key(), &parent));
    let Some(from) = from else { return };
    let fork = fork_id(key).is_some();
    let servers_of = if fork { key.to_string() } else { parent };
    let cmd = agent::Cmd::Fork { key: key.to_string(), from, servers_of, read_only: !fork };
    events::agent_msg(app, cmds, AgentMsg::Link(LinkMsg::Send(cmd)));
}

/// The fork of a side chat or a fork is there: its first question goes with the boundary, and the
/// parent of a fork hears of it (ASIDE-3, FORK-2, FORK-11).
pub(crate) fn side_forked(app: &mut App, cmds: &mut Commands, key: &str) {
    let Some(out) = take_pending(app, cmds, key) else { return };
    if let Some(id) = fork_id(key) {
        forks::tell_parent(app, cmds, id, &format!("started with the question: {}", out.question));
    }
    let text = bounded(app, cmds, key, out.text);
    let cmd = agent::Cmd::Prompt { key: key.to_string(), known: None, text, attach: out.attach, reads: out.reads };
    events::agent_msg(app, cmds, AgentMsg::Link(LinkMsg::Send(cmd)));
}

/// The first question of the tab `key`, while its fork is made; it leaves the tab.
fn take_pending(app: &mut App, cmds: &mut Commands, key: &str) -> Option<Outgoing> {
    sides_msg(app, cmds, SidesMsg::TakePending(key.to_string())).into_iter().find_map(|o| if let SidesOut::Pending(out) = o { Some(*out) } else { None })
}

/// The text of a question to the thread `key`: with the boundary when it is the first one that the
/// fork of a side chat or a fork gets (ASIDE-3, FORK-11), and with the notices of the forks for the
/// thread of an agent session (FORK-2).
pub(crate) fn bounded(app: &mut App, cmds: &mut Commands, key: &str, text: String) -> String {
    let text = forks::with_tells(app, cmds, key, text);
    let boundary = sides_msg(app, cmds, SidesMsg::Bound(key.to_string())).into_iter().find_map(|o| if let SidesOut::Boundary(b) = o { Some(b) } else { None });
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
    let msg = AgentMsg::Transcript(TMsg::Unsend { key: key.to_string(), question: out.question });
    let outs = events::agent_update(app, cmds, msg);
    outs.into_iter().find_map(|o| if let AgentOut::Transcript(TOut::Unsent { parts, .. }) = o { Some(parts.join("\n")) } else { None })
}

/// The fork of a tab failed: its questions go back into its input (ASIDE-18).
pub(crate) fn side_failed(app: &mut App, cmds: &mut Commands, key: &str) {
    if let Some(text) = unsend_side(app, cmds, key) {
        input_of_key(app, cmds, key, ComposerMsg::PutBack(text));
    }
}

/// The agent cannot fork at all: the tab closes, its questions go back into the input of the
/// thread, and the thread says why (ASIDE-6).
pub(crate) fn side_refused(app: &mut App, cmds: &mut Commands, key: &str, text: String) {
    let Some(thread) = app.agent.sides().session_of(key).map(session_key) else { return };
    let sent = unsend_side(app, cmds, key);
    let waiting = events::agent_update(app, cmds, AgentMsg::Transcript(TMsg::TakeQueue(key.to_string())));
    let waiting = waiting.into_iter().find_map(|o| if let AgentOut::Transcript(TOut::Queued { parts, .. }) = o { Some(parts) } else { None }).unwrap_or_default();
    // The draft keeps its chips: their contexts and files go with their labels.
    let draft = input_of_key(app, cmds, key, ComposerMsg::TakeMessage).into_iter().find_map(|o| if let ComposerOut::Message(q, chips) = o { Some(chips::inline(&q, &chips, composer::shown_chip)) } else { None });
    let text_back: Vec<String> = sent.into_iter().chain(waiting).chain(draft).filter(|t| !t.trim().is_empty()).collect();
    close_side_key(app, cmds, key);
    if !text_back.is_empty() {
        input_of_key(app, cmds, &thread, ComposerMsg::PutBack(text_back.join("\n")));
    }
    say_in(app, cmds, &thread, Item::Error(text));
}

/// The agent stopped, and the forks with it. Each side chat stays (ASIDE-24); its next question
/// goes to a new read-only fork of its own session, so that it keeps its history and can never edit
/// (ASIDE-2). A first question that waited for its fork goes back into its input.
pub(crate) fn reopen_sides(app: &mut App, cmds: &mut Commands) {
    let keys: Vec<(String, bool)> = (0..SESSIONS).flat_map(|s| app.agent.sides().of(s).iter().map(|x| (x.key().to_string(), x.fork().is_some())).collect::<Vec<_>>()).collect();
    for (key, fork) in keys {
        if let Some(text) = unsend_side(app, cmds, &key) {
            input_of_key(app, cmds, &key, ComposerMsg::PutBack(text));
        }
        if fork {
            sides_msg(app, cmds, SidesMsg::Waits { key, waits: false });
            continue;
        }
        if let Some(old) = app.agent.threads().get(&key).and_then(|t| t.session.clone()) {
            events::agent_msg(app, cmds, AgentMsg::Transcript(TMsg::Unsession(key.clone())));
            sides_msg(app, cmds, SidesMsg::Refork { key, from: old });
        }
    }
}

#[path = "side_chat_keys.rs"]
mod keys;
pub(crate) use keys::{click_side_tab, close_children_of, may_start_thread, side_refuses, step_tab};
