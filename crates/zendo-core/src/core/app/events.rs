//! The messages and the out-messages of the agent group in the root, and what the group heard from
//! the agent that the root does.
use super::{App, Commands, Event, Item, SESSIONS, agent};
use crate::core::agent::{Heard, Out as AgentOut};
use crate::core::app::shown;
use crate::core::app::{
    chat_keys, cmd, files_apply, forks, hold as app_hold, info, questions, side_chat, side_info,
};
use crate::core::shared::agent::{is_side, is_tab, session_of};
use crate::core::{agent as core_agent, docs};

/// A message of the agent group: the root does what the group cannot do alone (COMP-3).
pub(in crate::core) fn agent_msg(app: &mut App, cmds: &mut Commands, msg: core_agent::Msg) {
    let outs = agent_update(app, cmds, msg);
    agent_said(app, cmds, outs);
}

/// A command for the agent: the link of the group sends it while the agent runs (ADR 0008).
pub(in crate::core) fn to_agent(app: &mut App, cmds: &mut Commands, cmd: agent::Cmd) {
    agent_msg(app, cmds, core_agent::Msg::send(cmd));
}

/// A message of the agent group: the commands of the link and of the terminals go into their
/// parts of the step, after the asks of the library, and the commands of the other children of
/// the group into the step, with the cancel of an old open of a chip in its order before the new
/// open; the other outs come back to the caller.
pub(in crate::core) fn agent_update(
    app: &mut App,
    cmds: &mut Commands,
    msg: core_agent::Msg,
) -> Vec<AgentOut> {
    let outs = shown::agent(app, msg);
    let mut rest = Vec::new();
    for out in outs {
        match out {
            // The group names its commands (`Out::is_command`), as `Agent::answer` keeps them, and
            // `asks_said` puts each into its part of the step.
            out if out.is_command() => said::asks_said(cmds, out),
            out => rest.push(out),
        }
    }
    rest
}

/// The text `text` goes back into the input of the thread `key`, also while another one is active.
fn put_back(app: &mut App, cmds: &mut Commands, key: &str, text: String) {
    side_chat::input_of_key(app, cmds, key, |n| core_agent::Msg::input_put_back(n, text));
}

/// Keep the session ID of the thread `key` in the repository (CLAUDE-5).
fn keep_session(app: &mut App, cmds: &mut Commands, key: &str) {
    // A side chat is not kept (ASIDE-13).
    if is_side(key) {
        return;
    }
    let Some(id) = app
        .agent
        .threads()
        .get(key)
        .and_then(|t| t.session().map(String::from))
    else {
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
        Heard::Session { key, resumed } => session_started(app, cmds, &key, resumed),
        Heard::Question { key, ask } => questions::on_question(app, cmds, key, ask),
        Heard::TurnEnd { key, stop } => turn_end(app, cmds, key, stop),
        Heard::Error { key, text } => on_error(app, cmds, key, text),
        Heard::Exited { text } => on_exited(app, cmds, text),
        Heard::NotSent { key } => question_not_sent(app, cmds, key),
    }
}

/// The thread `key` got its session: a side chat sends its first question (ASIDE-3). A session
/// of an agent that takes no start instructions says that it did not get the file (CLAUDE-84); a
/// new thread asks for the rename of the start instructions while only their old name is there,
/// and zendo does not read it (CLAUDE-85).
fn session_started(app: &mut App, cmds: &mut Commands, key: &str, resumed: bool) {
    side_chat::side_forked(app, cmds, key);
    if session_of(key) == SESSIONS && !is_tab(key) {
        return;
    }
    let library = app.docs.library_view();
    let unsent = library.instructions.is_some() && !app.agent.takes_instructions();
    let none_taken = "this agent takes no start instructions, so it did not get \
                      .zendo/instructions_on_session_start.md";
    let rename = "rename .zendo/prompt.md to .zendo/instructions_on_session_start.md: \
                  zendo reads only the new name";
    let lines = [
        unsent.then_some(none_taken),
        (!resumed && library.only_old_prompt).then_some(rename),
    ];
    for line in lines.into_iter().flatten() {
        let item = Item::Info(line.into());
        agent_msg(
            app,
            cmds,
            core_agent::Msg::thread_item(key.to_string(), item),
        );
    }
}

/// The turn of the thread `key` ended with `stop`: the forks that waited for it go, the editor
/// ends what the agent said into it, and the thread ends its turn.
fn turn_end(app: &mut App, cmds: &mut Commands, key: String, stop: String) {
    forks::forks_after_turn(app, cmds, &key);
    let held = app_hold::holds(app, &key);
    agent_msg(app, cmds, core_agent::Msg::thread_turn_end(key, stop, held));
}

/// An error of the agent, in its thread or in the thread of the session. Only an error of a tab
/// itself fails its fork (ASIDE-18).
fn on_error(app: &mut App, cmds: &mut Commands, key: Option<String>, text: String) {
    let tab = key.clone().filter(|k| is_tab(k));
    let key = key.unwrap_or_else(|| side_info::thread_key(app));
    let item = Item::Error(error_text(app, text));
    agent_msg(app, cmds, core_agent::Msg::thread_item(key, item));
    if let Some(tab) = tab {
        side_chat::side_failed(app, cmds, &tab);
    }
}

/// The question of the thread `key` did not go to the agent: the write of a note that it reads
/// failed, and the thread said why with the step for the user. It ends its turn,
/// as after an error of the agent, and the question goes back into the input to be sent again
/// (COMMAND-7, FAIL-6; the default C7-1 until the user decides).
fn question_not_sent(app: &mut App, cmds: &mut Commands, key: String) {
    // The questions of the queue read the note that is not saved: they go back into the input
    // after the question, and none goes at the end of the turn (S72-10). The thread said why.
    chat_keys::queue_to_input(app, cmds, &key);
    agent_msg(
        app,
        cmds,
        core_agent::Msg::Event(Event::TurnEnd {
            key: key.clone(),
            stop: "not sent".into(),
        }),
    );
    // The group puts its last question back into the input of the thread (CLAUDE-47).
    let back = core_agent::Wish::QuestionBack {
        key,
        fallback: app.state.session,
    };
    agent_msg(app, cmds, core_agent::Msg::Wish(back));
}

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
    agent_msg(app, cmds, core_agent::Msg::jobs_drop());
    agent_msg(app, cmds, core_agent::Msg::threads_exited());
    // No answer ends the mark of "say it here" now: it goes with the agent (NOTE-27).
    files_apply::docs_msg(app, cmds, docs::Msg::editor_end_say());
    agent_msg(app, cmds, core_agent::Msg::agent_down(text));
    // The forks went with the agent: a side chat must not come back as a session that edits.
    agent_msg(
        app,
        cmds,
        core_agent::Msg::Wish(core_agent::Wish::ReopenSides),
    );
    let key = side_info::thread_key(app);
    if app_hold::holds(app, &key) {
        return agent_msg(
            app,
            cmds,
            core_agent::Msg::hold_turn_ended(session_of(&key)),
        );
    }
    chat_keys::queue_to_input(app, cmds, &key);
}

/// The user sends a question from the chat input of the thread `key`: the mark of "say it here"
/// that waits for its question there takes it (NOTE-27).
pub(in crate::core) fn say_sent(app: &mut App, cmds: &mut Commands, key: String) {
    files_apply::docs_msg(app, cmds, docs::Msg::editor_say_sent(key));
}

/// The question that came to the thread `key` has the number `n` (RESP-1, NOTE-27).
fn say_numbered(app: &mut App, cmds: &mut Commands, key: String, n: usize) {
    let numbered = docs::Msg::editor_say_numbered(key, n);
    files_apply::docs_msg(app, cmds, numbered);
}

/// The turn of the question `n` of the thread `key` ended: the mark of "say it here" ends with
/// the turn of its own question (NOTE-27).
fn say_answered(app: &mut App, cmds: &mut Commands, key: String, n: Option<usize>) {
    let ended = docs::Msg::editor_say_turn_ended(key, n);
    files_apply::docs_msg(app, cmds, ended);
}

/// The questions `ns` of the thread `key` went back into the chat input: the mark of "say it
/// here" whose question is one of them takes its question again when the user sends it (NOTE-27).
fn say_withdrawn(app: &mut App, cmds: &mut Commands, key: String, ns: Vec<usize>) {
    let withdrawn = docs::Msg::editor_say_withdrawn(key, ns);
    files_apply::docs_msg(app, cmds, withdrawn);
}

#[path = "events_said.rs"]
mod said;
pub(in crate::core) use said::agent_said;
