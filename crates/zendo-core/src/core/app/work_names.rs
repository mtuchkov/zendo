//! The names of the agent sessions, joined with the app: the parent of the names component
//! (`crate::core::agent::names`) asks the agent or its API, and keeps the names in the state of the
//! repository (COMP-7, NAMES-3).
use super::{App, Instant};
use crate::core::agent;
use crate::core::agent::names::{Msg as NamesMsg, NAME_PROMPT, Out as NamesOut, conversation};
use crate::core::agent::transcript;
use crate::core::app::{Commands, SESSIONS, cmd, events, session_key};

/// The name of agent session `n`, if its Claude session has one (NAMES-3).
pub fn session_name(app: &App, n: usize) -> Option<String> {
    claude_session(app, n).and_then(|id| app.state.names.get(&id).cloned())
}

/// Claude Code started a Claude session in agent session `n`. After `/clear` it is a new
/// conversation without a name; a resume keeps the name, also under a new session ID (NAMES-4,
/// NAMES-7). The agent session continues the new session ID afterwards.
pub(in crate::core) fn claude_session_started(
    app: &mut App,
    cmds: &mut Commands,
    n: usize,
    id: String,
    clear: bool,
) {
    let key = session_key(n);
    let old = claude_session(app, n);
    if old.as_deref() == Some(id.as_str()) {
        return;
    }
    let name = old
        .and_then(|o| app.state.names.remove(&o))
        .filter(|_| !clear);
    if let Some(name) = name {
        app.state.names.insert(id.clone(), name);
    }
    app.state
        .set_session(&app.cfg.threads_key(), &key, id.clone());
    cmd::save_state(app, cmds);
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Transcript(transcript::Msg::Started { key, id, clear }),
    );
}

/// The session ID of the Claude session of agent session `n`.
fn claude_session(app: &App, n: usize) -> Option<String> {
    app.state.session(&app.cfg.threads_key(), &session_key(n))
}

/// The names of the other agent sessions (NAMES-2).
fn taken_names(app: &App, n: usize) -> Vec<String> {
    (0..SESSIONS)
        .filter(|m| *m != n)
        .filter_map(|m| session_name(app, m))
        .collect()
}

/// What the names tell the root: ask for a name, or keep it (COMP-3).
pub(in crate::core) fn names_said(app: &mut App, cmds: &mut Commands, out: NamesOut) {
    match out {
        NamesOut::Ask { n, id } => ask_name(app, cmds, n, id),
        NamesOut::Named { id, name } => {
            app.state.names.insert(id, name);
            cmd::save_state(app, cmds);
        }
    }
}

/// The time at which a running turn is long enough for the next question for a name
/// (NAMES-10); none when no turn of a session without a name runs, or the time is over.
pub(in crate::core) fn name_at(app: &App) -> Option<Instant> {
    let at = |n: usize| {
        app.agent.names().next_at(
            &claude_session(app, n)?,
            app.agent.threads().get(&session_key(n))?.busy?,
        )
    };
    (0..SESSIONS)
        .filter(|n| session_name(app, *n).is_none())
        .filter_map(at)
        .filter(|at| *at > app.now.instant)
        .min()
}

/// Each agent session with no name yet, and its Claude session: the agent group asks for the name
/// of the first one that is due (NAMES-1, NAMES-3).
pub(in crate::core) fn unnamed(app: &App) -> Vec<(usize, String)> {
    (0..SESSIONS)
        .filter(|n| session_name(app, *n).is_none())
        .filter_map(|n| claude_session(app, n).map(|id| (n, id)))
        .collect()
}

/// Ask for the name of agent session `n` now: the link asks the light model while one answers,
/// else the agent group asks in a throwaway session (NAMES-15, NAMES-16).
fn ask_name(app: &mut App, cmds: &mut Commands, n: usize, id: String) {
    let Some(t) = app.agent.threads().get(&session_key(n)) else {
        return;
    };
    let messages = conversation(&t.items);
    let prompt = NAME_PROMPT
        .replace("{{TAKEN}}", &taken_names(app, n).join(", "))
        .replace("{{MESSAGES}}", &messages);
    events::agent_msg(app, cmds, agent::Msg::ask_name(n, id, prompt));
}

/// The answer for the name of agent session `n`, of the light model or of a throwaway session: its
/// first free word names the session, while its Claude session is still `id` and has no name yet
/// (NAMES-2, NAMES-10, NAMES-17).
pub(in crate::core) fn named(
    app: &mut App,
    cmds: &mut Commands,
    n: usize,
    id: String,
    answer: &str,
) {
    let open = claude_session(app, n).as_ref() == Some(&id) && !app.state.names.contains_key(&id);
    let msg = NamesMsg::Answer {
        id,
        open,
        taken: taken_names(app, n),
        answer: answer.to_string(),
    };
    events::agent_msg(app, cmds, agent::Msg::Names(msg));
}
