//! Events from the agent.
use super::{App, CONTINUE, Cmd, Commands, Event, Item, RECAP_PREFIX, SESSIONS, ToolUse, agent};
use crate::core::agent::Out as AgentOut;
use crate::core::transcript::{Msg as TMsg, Out as TOut};

pub(crate) fn on_agent(app: &mut App, cmds: &mut Commands, e: Event) {
    let now = app.now.instant;
    // Each event of a turn is news (ACT-2).
    if let Some(key) = event_key(&e) {
        agent_msg(app, cmds, crate::core::agent::Msg::Transcript(TMsg::News { key, now }));
    }
    // Recaps run in throwaway sessions and never reach the chat.
    if event_key(&e).as_deref().is_some_and(|k| k.starts_with(RECAP_PREFIX)) {
        return on_recap_event(app, cmds, e);
    }
    if event_key(&e).is_some_and(|k| app.agent.threads().get(&k).is_some_and(|t| t.dropped)) {
        return on_dropped(app, cmds, e);
    }
    // A side chat that the user closed: its late messages do not show, and it may not edit.
    if event_key(&e).is_some_and(|k| crate::core::side_chats::is_side(&k) && app.agent.sides().session_of(&k).is_none()) {
        return on_closed_side(app, cmds, e);
    }
    if event_key(&e).as_deref().is_some_and(|k| k.starts_with(crate::core::images::IMAGE_PREFIX)) {
        return crate::core::app::work::on_image_event(app, cmds, e);
    }
    let msg = match e {
        Event::Ready { agent, can_image, can_fork, .. } => {
            return agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Ready { name: agent, images: can_image, fork: can_fork }));
        }
        Event::Session { key, id, resumed } => {
            agent_msg(app, cmds, crate::core::agent::Msg::Transcript(TMsg::Session { key: key.clone(), id, resumed }));
            return crate::core::app::side_chat::side_forked(app, cmds, &key);
        }
        Event::Replay { key, user, text } => TMsg::Replay { key, user, text },
        Event::UserText { key, text } => TMsg::User { key, text, now },
        Event::Text { key, text } => TMsg::Text { key, text, now },
        Event::Thought { key } => TMsg::Thought { key },
        Event::Question { key, request, questions } => return crate::core::app::questions::on_question(app, cmds, key, request, questions),
        Event::Tool { key, id, title, kind, state, mut info } => {
            info.place = info.place.map(|p| in_root(app, &p));
            info.error = info.error.and_then(|e| e.lines().map(str::trim).find(|l| !l.is_empty()).map(str::to_string));
            TMsg::Tool { key, tool: ToolUse { id, title, kind, state, info, ..Default::default() }, now }
        }
        // A fork asks for each edit outside its worktree (FORK-10).
        Event::Permission { key, request, title, kind, diffs, choices } if let Some(id) = crate::core::side_chats::fork_id(&key) => {
            return crate::core::app::forks::fork_permission(app, cmds, id, (key, request, title, kind, diffs, choices));
        }
        // The agent edits without a question to the user (CLAUDE-33); the tool line shows it.
        Event::Permission { request, choices, .. } => {
            let allow = choices.iter().find(|c| c.allow && !c.always).or_else(|| choices.iter().find(|c| c.allow));
            return agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(agent::Cmd::Answer { request, option: allow.map(|c| c.id.clone()) })));
        }
        Event::Blocked { key, title } => TMsg::Item { key, item: Item::Blocked(title), now },
        Event::TurnEnd { key, stop } => {
            crate::core::app::forks::forks_after_turn(app, cmds, &key);
            if app.docs.writer().say().is_some_and(|s| s.key == key) {
                crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::EndSay));
            }
            TMsg::TurnEnd { held: crate::core::app::hold::holds(app, &key), key, stop, now: app.now }
        }
        Event::Refused { key, text } => return crate::core::app::side_chat::side_refused(app, cmds, &key, text),
        Event::Error { key, text } => return on_error(app, cmds, key, text),
        Event::Exited { text } => return on_exited(app, cmds, text),
        Event::Commands { list } => return agent_msg(app, cmds, crate::core::agent::Msg::Commands(list)),
    };
    agent_msg(app, cmds, crate::core::agent::Msg::Transcript(msg));
}

/// An error of the agent, in its thread or in the thread of the session. Only an error of a tab
/// itself fails its fork (ASIDE-18).
fn on_error(app: &mut App, cmds: &mut Commands, key: Option<String>, text: String) {
    let tab = key.clone().filter(|k| crate::core::side_chats::is_tab(k));
    let key = key.unwrap_or_else(|| crate::core::app::side_info::thread_key(app));
    let item = Item::Error(error_text(app, text));
    agent_msg(app, cmds, crate::core::agent::Msg::Transcript(TMsg::Item { key, item, now: app.now.instant }));
    if let Some(tab) = tab {
        crate::core::app::side_chat::side_failed(app, cmds, &tab);
    }
}

/// The question of the thread `key` did not go to the agent: the write of a note that it reads
/// failed for the reason `why`. The thread says so with the step for the user and ends its turn,
/// as after an error of the agent, and the question goes back into the input to be sent again
/// (COMMAND-7, FAIL-6; the default C7-1 until the user decides).
pub(crate) fn question_not_sent(app: &mut App, cmds: &mut Commands, key: String, why: &str) {
    // The questions of the queue read the note that is not saved: they go back into the input
    // after the question, and none goes at the end of the turn (S72-10).
    let queued = app.agent.threads().get(&key).is_some_and(|t| !t.queue.is_empty());
    let after = if queued { "; the questions after it went back into the input too" } else { "" };
    let text = format!("the question did not go, as the note was not saved ({why}): save the note, then send the question again{after}");
    on_agent(app, cmds, Event::Error { key: Some(key.clone()), text });
    let question = app.agent.threads().get(&key).and_then(|t| t.items.iter().rev().find_map(|i| if let Item::User(q) = i { Some(q.clone()) } else { None }));
    crate::core::app::chat_keys::queue_to_input(app, cmds, &key);
    on_agent(app, cmds, Event::TurnEnd { key: key.clone(), stop: "not sent".into() });
    let session = crate::core::app::side_info::slot_of_key(app, &key);
    if let Some(question) = question {
        agent_msg(app, cmds, crate::core::agent::Msg::Input { session, msg: crate::core::app::ComposerMsg::PutBack(question) });
    }
}

/// A message of the agent group: the root does what the group cannot do alone (COMP-3).
pub fn agent_msg(app: &mut App, cmds: &mut Commands, msg: crate::core::agent::Msg) {
    agent_step(app, cmds, msg);
}

/// A message of the agent group, and whether a question for a name or a title went: the ticks of
/// the names and the titles ask one at a time.
pub(crate) fn agent_step(app: &mut App, cmds: &mut Commands, msg: crate::core::agent::Msg) -> bool {
    let outs = agent_update(app, cmds, msg);
    agent_said(app, cmds, outs)
}

/// A message of the agent group: the commands of the link and of the terminals go into their
/// parts of the step, after the asks of the library, and the commands of the other children of
/// the group into the step; the other outs come back to the caller.
pub(crate) fn agent_update(app: &mut App, cmds: &mut Commands, msg: crate::core::agent::Msg) -> Vec<AgentOut> {
    let outs = app.agent.update(msg, app.now.instant);
    let mut rest = Vec::new();
    for out in outs {
        match out {
            AgentOut::LinkAsk(cmd) => cmds.link.push(cmd),
            AgentOut::TermsAsk(cmd) => cmds.terms.push(cmd),
            AgentOut::Ask(cmd) => cmds.push(Cmd::AgentGroup(cmd)),
            other => rest.push(other),
        }
    }
    rest
}

/// The root does the out-messages of the agent group; true when a question went (`agent_step`).
pub(crate) fn agent_said(app: &mut App, cmds: &mut Commands, outs: Vec<AgentOut>) -> bool {
    let mut asked = false;
    for out in outs {
        match out {
            AgentOut::Flash(text) => crate::core::app::info::flash(app, crate::core::app::info::names(app).fill(&text)),
            AgentOut::Reload => crate::core::app::files::reload(app, cmds),
            AgentOut::DraftsDue => crate::core::app::chat::save_drafts(app, cmds),
            AgentOut::StartCli { n, stopped } => crate::core::app::cli::start_cli(app, cmds, n, stopped.then_some(CONTINUE)),
            AgentOut::Transcript(out) => from_transcript(app, cmds, out),
            AgentOut::Board(out) => super::board::board_said(app, cmds, out),
            AgentOut::Terms(out) => super::terminal::terms_said(app, cmds, out),
            AgentOut::Names(out) => asked |= crate::core::app::work::names_said(app, cmds, out),
            AgentOut::Titles(out) => asked |= crate::core::app::work::titles_said(app, cmds, out),
            // The only out of the view is a key that the transcript did not use: the caller of
            // the key reads it (`key_transcript`).
            AgentOut::View(_) => {}
            AgentOut::TermIo(out) => super::cli::io_said(app, cmds, out),
            AgentOut::Jobs(out) => asked |= jobs_said(app, cmds, out),
            AgentOut::Input { session, out: crate::core::app::ComposerOut::ListFiles } => cmds.push(Cmd::ListFiles { root: app.cfg.root.clone(), session }),
            AgentOut::Sides(out) => super::forks::sides_said(app, cmds, out),
            // The callers of the chat input read the other outs (`chat::input`, `chat_input_msg`,
            // `chip_msg`).
            AgentOut::Input { .. } | AgentOut::Edit { .. } | AgentOut::Window { .. } => {}
            AgentOut::LinkAsk(cmd) => cmds.link.push(cmd),
            AgentOut::TermsAsk(cmd) => cmds.terms.push(cmd),
            AgentOut::Ask(cmd) => cmds.push(Cmd::AgentGroup(cmd)),
        }
    }
    asked
}

/// What the jobs tell the root. True when a review started or a file took its question.
fn jobs_said(app: &mut App, cmds: &mut Commands, out: crate::core::jobs::Out) -> bool {
    use crate::core::jobs::Out;
    match out {
        // The group told the agent to forget the throwaway session already.
        Out::Ended { job, .. } => crate::core::app::work::job_ended(app, cmds, *job),
        Out::Recaps(out) => crate::core::app::work::recaps_said(app, cmds, out),
        Out::Reviews(out) => return crate::core::app::work::reviews_said(app, cmds, out),
        Out::Meta(out) => return crate::core::app::work::meta_said(app, cmds, out),
    }
    false
}

/// What the transcript tells the root: keep the session, reload, end the turn, send the next
/// question, put the queue back into the input, open a session.
fn from_transcript(app: &mut App, cmds: &mut Commands, out: TOut) {
    match out {
        TOut::KeepSession(key) => keep_session(app, cmds, &key),
        TOut::Dispatch { key, out } => crate::core::app::chat::dispatch(app, cmds, key, out),
        // The input of the thread, also while another one is active (CLAUDE-47, ASIDE-12).
        TOut::Queued { key, parts } | TOut::Unsent { key, parts } => {
            crate::core::app::side_chat::input_of_key(app, cmds, &key, crate::core::app::ComposerMsg::PutBack(parts.join("\n")));
        }
        TOut::Open(key) => {
            let known = app.state.session(&app.cfg.threads_key(), &key);
            agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(agent::Cmd::Open { key, known })));
        }
        TOut::CliAnswered(key) => agent_msg(app, cmds, crate::core::agent::Msg::Board(crate::core::board_link::Msg::TurnEnded(crate::core::app::side_info::id_of_key(&key).unwrap_or(SESSIONS)))),
        TOut::Reload => crate::core::app::files::reload(app, cmds),
        TOut::Ended { key, stop, follows, next } => {
            crate::core::app::attention::chat_turn_ended(app, cmds, &key, &stop, follows);
            if let Some(n) = crate::core::app::side_info::id_of_key(&key) {
                agent_msg(app, cmds, crate::core::agent::Msg::Board(crate::core::board_link::Msg::TurnEnded(n)));
            }
            crate::core::app::files::reload(app, cmds);
            if let Some(out) = next {
                crate::core::app::chat::dispatch(app, cmds, key, out);
            }
        }
        // The agent group does these itself.
        TOut::Held(_) | TOut::Prompt { .. } | TOut::Reply { .. } => {}
    }
}

/// Keep the session ID of the thread `key` in the repository (CLAUDE-5).
fn keep_session(app: &mut App, cmds: &mut Commands, key: &str) {
    // A side chat is not kept (ASIDE-13).
    if crate::core::side_chats::is_side(key) {
        return;
    }
    let Some(id) = app.agent.threads().get(key).and_then(|t| t.session.clone()) else { return };
    if app.state.session(&app.cfg.threads_key(), key).as_ref() != Some(&id) {
        app.state.set_session(&app.cfg.threads_key(), key, id);
        crate::core::app::cmd::save_state(app, cmds);
    }
}

use crate::core::agent::session_of;

/// The error of the agent, with what the user can do about a missing login.
fn error_text(app: &App, text: String) -> String {
    match crate::core::app::info::profile(app) {
        Some(p) if text.contains("Authentication required") => format!("{} is not logged in. Run `{}` once in a terminal and log in, then ask again.", p.name, p.cli),
        _ => text,
    }
}

/// The thread an event belongs to.
fn event_key(e: &Event) -> Option<String> {
    match e {
        Event::Session { key, .. }
        | Event::UserText { key, .. }
        | Event::Replay { key, .. }
        | Event::Text { key, .. }
        | Event::Thought { key }
        | Event::Tool { key, .. }
        | Event::Permission { key, .. }
        | Event::Question { key, .. }
        | Event::Blocked { key, .. }
        | Event::TurnEnd { key, .. }
        | Event::Refused { key, .. } => Some(key.clone()),
        Event::Error { key, .. } => key.clone(),
        _ => None,
    }
}

fn on_recap_event(app: &mut App, cmds: &mut Commands, e: Event) {
    match e {
        Event::Text { text, .. } => {
            agent_msg(app, cmds, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Text(text)));
        }
        Event::Permission { request, .. } => {
            agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(agent::Cmd::Answer { request, option: None })));
        }
        Event::Error { text, .. } => {
            agent_msg(app, cmds, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Failed(text)));
        }
        Event::TurnEnd { key, .. } => crate::core::app::work::recap_done(app, cmds, key),
        _ => {}
    }
}

/// A path of the agent from the root of the repository, when it is inside it.
fn in_root(app: &App, p: &str) -> String {
    std::path::Path::new(p).strip_prefix(&app.cfg.root).map_or_else(|_| p.to_string(), |r| r.display().to_string())
}

/// A late message of a side chat that the user closed: it does not show, and the agent gets *no* to
/// each of its requests (ASIDE-2, ASIDE-4).
fn on_closed_side(app: &mut App, cmds: &mut Commands, e: Event) {
    let cmd = match e {
        Event::Permission { request, .. } => agent::Cmd::Answer { request, option: None },
        Event::Question { request, .. } => agent::Cmd::Reply { request, picks: None },
        _ => return,
    };
    agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(cmd)));
}

/// A late message of a turn that the chat ended (HANDOFF-6): it does not show, the agent may not
/// edit, and the end of the turn makes the thread take messages again.
fn on_dropped(app: &mut App, cmds: &mut Commands, e: Event) {
    match e {
        Event::Permission { request, .. } => {
            agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Send(agent::Cmd::Answer { request, option: None })));
        }
        Event::TurnEnd { key, .. } => agent_msg(app, cmds, crate::core::agent::Msg::Transcript(TMsg::Undrop(key))),
        _ => {}
    }
}

fn on_exited(app: &mut App, cmds: &mut Commands, text: String) {
    agent_msg(app, cmds, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Drop));
    agent_msg(app, cmds, crate::core::agent::Msg::Transcript(TMsg::Exited));
    agent_msg(app, cmds, crate::core::agent::Msg::Link(crate::core::app::LinkMsg::Down(text)));
    // The forks went with the agent: a side chat must not come back as a session that edits.
    crate::core::app::side_chat::reopen_sides(app, cmds);
    let key = crate::core::app::side_info::thread_key(app);
    if crate::core::app::hold::holds(app, &key) {
        return agent_msg(app, cmds, crate::core::agent::Msg::Hold(crate::core::hold::Msg::TurnEnded(session_of(&key))));
    }
    crate::core::app::chat_keys::queue_to_input(app, cmds, &key);
}
