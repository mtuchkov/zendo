//! The messages and the out-messages of the agent group in the root, and what the group heard from
//! the agent that the root does.
use super::{App, Cmd, Commands, Event, Item, SafeCmd, agent};
use crate::core::agent::{Heard, Out as AgentOut};
use crate::core::app::{
    ComposerMsg, Task, chat_keys, cmd, files_apply, forks, hold as app_hold, info, questions,
    side_chat, side_info,
};
use crate::core::transcript::Msg as TMsg;
use crate::core::{agent as core_agent, docs, editor, hold as core_hold, jobs, link, side_chats};

/// A message of the agent group: the root does what the group cannot do alone (COMP-3).
pub fn agent_msg(app: &mut App, cmds: &mut Commands, msg: core_agent::Msg) {
    agent_step(app, cmds, msg);
}

/// A command for the agent: the link of the group sends it while the agent runs (ADR 0008).
pub(crate) fn to_agent(app: &mut App, cmds: &mut Commands, cmd: agent::Cmd) {
    agent_msg(app, cmds, core_agent::Msg::Link(link::Msg::Send(cmd)));
}

/// A question in the throwaway session `key`, with nothing beside its text: the link sets its name
/// model first, while the agent runs (NAMES-12, NAMES-16).
pub(crate) fn ask_throwaway(app: &mut App, cmds: &mut Commands, key: String, text: String) {
    agent_msg(
        app,
        cmds,
        core_agent::Msg::Link(link::Msg::Throwaway {
            key,
            text,
            attach: Vec::new(),
        }),
    );
}

/// Ask the light model `question` with `prompt`: the link asks it while a light model answers,
/// else it gives the prompt back, for a throwaway session (NAMES-15, NAMES-16).
pub(crate) fn ask_light(
    app: &mut App,
    cmds: &mut Commands,
    question: link::Question,
    prompt: String,
) -> Option<String> {
    let ask = link::Msg::AskApi {
        question,
        prompt,
        image: None,
    };
    let outs = agent_update(app, cmds, core_agent::Msg::Link(ask));
    let (unasked, rest): (Vec<_>, Vec<_>) = outs
        .into_iter()
        .partition(|o| matches!(o, AgentOut::Unasked { .. }));
    agent_said(app, cmds, rest);
    unasked.into_iter().find_map(|o| {
        if let AgentOut::Unasked { prompt, .. } = o {
            Some(prompt)
        } else {
            None
        }
    })
}

/// A message of the agent group, and whether a question for a name or a title went: the ticks of
/// the names and the titles ask one at a time.
pub(crate) fn agent_step(app: &mut App, cmds: &mut Commands, msg: core_agent::Msg) -> bool {
    let outs = agent_update(app, cmds, msg);
    agent_said(app, cmds, outs)
}

/// A message of the agent group: the commands of the link and of the terminals go into their
/// parts of the step, after the asks of the library, and the commands of the other children of
/// the group into the step, with the cancel of an old open of a chip in its order before the new
/// open; the other outs come back to the caller.
pub(crate) fn agent_update(
    app: &mut App,
    cmds: &mut Commands,
    msg: core_agent::Msg,
) -> Vec<AgentOut> {
    let outs = app.agent.update(msg, app.now);
    let mut rest = Vec::new();
    for out in outs {
        match out {
            AgentOut::LinkAsk(cmd) => cmds.link.push(Cmd::Agent(cmd)),
            AgentOut::TermsAsk(cmd) => cmds.terms.push(Cmd::Agent(cmd)),
            AgentOut::Ask(cmd) => cmds.push(Cmd::Agent(cmd)),
            AgentOut::ChipCancel { session, ticket } => {
                cmds.push(Cmd::Safe(SafeCmd::Cancel(Task::Chip(session), ticket)))
            }
            other => rest.push(other),
        }
    }
    rest
}

/// The text `text` goes back into the input of the thread `key`, also while another one is active.
fn put_back(app: &mut App, cmds: &mut Commands, key: &str, text: String) {
    side_chat::input_of_key(app, cmds, key, ComposerMsg::PutBack(text));
}

/// Keep the session ID of the thread `key` in the repository (CLAUDE-5).
fn keep_session(app: &mut App, cmds: &mut Commands, key: &str) {
    // A side chat is not kept (ASIDE-13).
    if side_chats::is_side(key) {
        return;
    }
    let Some(id) = app.agent.threads().get(key).and_then(|t| t.session.clone()) else {
        return;
    };
    if app.state.session(&app.cfg.threads_key(), key).as_ref() != Some(&id) {
        app.state.set_session(&app.cfg.threads_key(), key, id);
        cmd::save_state(app, cmds);
    }
}

/// What the group heard from the agent: the root does it with the data of the root, the docs, the
/// profile, the state, the attention and the side chats (COMP-3).
fn heard(app: &mut App, cmds: &mut Commands, heard: Heard) {
    match heard {
        Heard::Session { key } => side_chat::side_forked(app, cmds, &key),
        Heard::Question { key, ask } => questions::on_question(app, cmds, key, ask),
        Heard::TurnEnd { key, stop } => turn_end(app, cmds, key, stop),
        Heard::Refused { key, text } => side_chat::side_refused(app, cmds, &key, text),
        Heard::Error { key, text } => on_error(app, cmds, key, text),
        Heard::Exited { text } => on_exited(app, cmds, text),
        Heard::NotSent { key, why } => question_not_sent(app, cmds, key, &why),
    }
}

/// The turn of the thread `key` ended with `stop`: the forks that waited for it go, the editor
/// ends what the agent said into it, and the thread ends its turn.
fn turn_end(app: &mut App, cmds: &mut Commands, key: String, stop: String) {
    forks::forks_after_turn(app, cmds, &key);
    if app.docs.writer().say().is_some_and(|s| s.key == key) {
        files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::EndSay));
    }
    let end = TMsg::TurnEnd {
        held: app_hold::holds(app, &key),
        key,
        stop,
    };
    agent_msg(app, cmds, core_agent::Msg::Transcript(end));
}

/// An error of the agent, in its thread or in the thread of the session. Only an error of a tab
/// itself fails its fork (ASIDE-18).
fn on_error(app: &mut App, cmds: &mut Commands, key: Option<String>, text: String) {
    let tab = key.clone().filter(|k| side_chats::is_tab(k));
    let key = key.unwrap_or_else(|| side_info::thread_key(app));
    let item = Item::Error(error_text(app, text));
    agent_msg(
        app,
        cmds,
        core_agent::Msg::Transcript(TMsg::Item { key, item }),
    );
    if let Some(tab) = tab {
        side_chat::side_failed(app, cmds, &tab);
    }
}

/// The question of the thread `key` did not go to the agent: the write of a note that it reads
/// failed for the reason `why`. The thread says so with the step for the user and ends its turn,
/// as after an error of the agent, and the question goes back into the input to be sent again
/// (COMMAND-7, FAIL-6; the default C7-1 until the user decides).
fn question_not_sent(app: &mut App, cmds: &mut Commands, key: String, why: &str) {
    // The questions of the queue read the note that is not saved: they go back into the input
    // after the question, and none goes at the end of the turn (S72-10).
    let queued = app
        .agent
        .threads()
        .get(&key)
        .is_some_and(|t| !t.queue.is_empty());
    let after = if queued {
        "; the questions after it went back into the input too"
    } else {
        ""
    };
    let text = format!(
        "the question did not go, as the note was not saved ({why}): save the note, then send the question again{after}"
    );
    agent_msg(
        app,
        cmds,
        core_agent::Msg::Event(Event::Error {
            key: Some(key.clone()),
            text,
        }),
    );
    let question = app.agent.threads().get(&key).and_then(|t| {
        t.items.iter().rev().find_map(|i| {
            if let Item::User(q) = i {
                Some(q.clone())
            } else {
                None
            }
        })
    });
    chat_keys::queue_to_input(app, cmds, &key);
    agent_msg(
        app,
        cmds,
        core_agent::Msg::Event(Event::TurnEnd {
            key: key.clone(),
            stop: "not sent".into(),
        }),
    );
    let session = side_info::slot_of_key(app, &key);
    if let Some(question) = question {
        agent_msg(
            app,
            cmds,
            core_agent::Msg::input(session, ComposerMsg::PutBack(question)),
        );
    }
}

use crate::core::agent::session_of;

/// The error of the agent, with what the user can do about a missing login.
fn error_text(app: &App, text: String) -> String {
    match info::profile(app) {
        Some(p) if text.contains("Authentication required") => format!(
            "{} is not logged in. Run `{}` once in a terminal and log in, then ask again.",
            p.name, p.cli
        ),
        _ => text,
    }
}

fn on_exited(app: &mut App, cmds: &mut Commands, text: String) {
    agent_msg(app, cmds, core_agent::Msg::Jobs(jobs::Msg::Drop));
    agent_msg(app, cmds, core_agent::Msg::Transcript(TMsg::Exited));
    agent_msg(app, cmds, core_agent::Msg::Link(link::Msg::Down(text)));
    // The forks went with the agent: a side chat must not come back as a session that edits.
    side_chat::reopen_sides(app, cmds);
    let key = side_info::thread_key(app);
    if app_hold::holds(app, &key) {
        return agent_msg(
            app,
            cmds,
            core_agent::Msg::Hold(core_hold::Msg::TurnEnded(session_of(&key))),
        );
    }
    chat_keys::queue_to_input(app, cmds, &key);
}

#[path = "events_said.rs"]
mod said;
pub(crate) use said::agent_said;
#[cfg(test)]
pub(in crate::core::app) use said::jobs_said;

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;
