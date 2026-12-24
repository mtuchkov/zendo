//! `/new <text>`, a command of zendo: a new thread in the zendo session, then the text as a
//! question with the context of the chat input (HISTORY-8 to HISTORY-10, ADR 0027). `ctrl-n` starts
//! the same new thread.
use super::{App, Commands, Outgoing, SESSIONS, agent, session_key};
use crate::core::agent as core_agent;
use crate::core::agent::transcript;
use crate::core::app::{chat, cmd, events, side_chat};

/// The text after `/new` when a question is the command `/new`.
pub fn strip_new(q: &str) -> Option<&str> {
    let rest = q.strip_prefix("/new")?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim_start())
}

/// The thread of `key` ends: the next question starts a new Claude session, and the name of
/// the old one goes (HISTORY-2, NAMES-4).
pub(in crate::core) fn fresh_thread(app: &mut App, cmds: &mut Commands, key: &str) {
    forget_thread(app, cmds, key);
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Transcript(transcript::Msg::Fresh {
            key: key.to_string(),
            keep_queue: false,
        }),
    );
}

/// `/new`: a new thread, then its text, if it has some. The questions that wait for the end of
/// the turn wait in the new thread (HISTORY-8, HISTORY-9, HISTORY-10).
pub(in crate::core) fn dispatch_fresh(
    app: &mut App,
    cmds: &mut Commands,
    key: String,
    out: Outgoing,
) {
    forget_thread(app, cmds, &key);
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Transcript(transcript::Msg::Fresh {
            key: key.clone(),
            keep_queue: true,
        }),
    );
    if !out.text.is_empty() {
        let question = strip_new(&out.question)
            .unwrap_or(&out.question)
            .to_string();
        return chat::dispatch(
            app,
            cmds,
            key,
            Outgoing {
                fresh: false,
                question,
                ..out
            },
        );
    }
    events::agent_msg(
        app,
        cmds,
        core_agent::Msg::Transcript(transcript::Msg::Next(key)),
    );
}

/// The agent and the state forget the Claude session of the thread `key`, and its name.
fn forget_thread(app: &mut App, cmds: &mut Commands, key: &str) {
    // The side chats and the forks of a thread end with it (ASIDE-24, FORK-21).
    if let Some(s) = (0..SESSIONS).find(|n| session_key(*n) == key) {
        side_chat::close_children_of(app, cmds, s);
    }
    events::to_agent(
        app,
        cmds,
        agent::Cmd::Forget {
            key: key.to_string(),
        },
    );
    if let Some(id) = app.state.take_session(&app.cfg.threads_key(), key) {
        app.state.names.remove(&id);
    }
    cmd::save_state(app, cmds);
}

#[cfg(test)]
#[path = "fresh_tests.rs"]
mod tests;
