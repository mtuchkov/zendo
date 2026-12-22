//! The reads of the tabs of the second row for the root: the thread of the agent session behind a
//! tab, the slot of the chat input that shows, and the zendo sessions with their forks (ASIDE-12,
//! FORK-3, FORK-18, FORK-20).
use super::{App, SESSIONS, session_key};
use crate::core::app::work::names;
use crate::core::side_chats;
use crate::core::side_chats::fork_key;

/// The thread of the active agent session, also while one of its tabs shows.
pub fn thread_key(app: &App) -> String {
    session_key(side_session(app))
}

/// The agent session whose tabs and inputs the chat shows.
pub fn side_session(app: &App) -> usize {
    app.state.session.min(SESSIONS - 1)
}

/// The slot of the chat input that shows: of the tab that shows, else of the agent session.
pub fn input_slot(app: &App) -> usize {
    let s = side_session(app);
    app.agent
        .sides()
        .shown(s)
        .and_then(|k| app.agent.sides().get(k))
        .map_or(app.state.session, |side| side.input())
}

/// The slot of the chat input of the thread `key`: of its tab, of its agent session, or of the
/// active agent session (ASIDE-12, CLAUDE-47).
pub fn slot_of_key(app: &App, key: &str) -> usize {
    match app.agent.sides().get(key) {
        Some(side) => side.input(),
        None => (0..SESSIONS)
            .find(|n| session_key(*n) == key)
            .unwrap_or(app.state.session),
    }
}

/// The key of the thread of zendo session `id`: an agent session or a fork.
pub fn key_of_id(id: usize) -> String {
    if id < SESSIONS {
        session_key(id)
    } else {
        fork_key(id)
    }
}

/// The zendo session of the thread `key`: an agent session or a fork.
pub fn id_of_key(key: &str) -> Option<usize> {
    (0..SESSIONS)
        .find(|n| session_key(*n) == key)
        .or_else(|| side_chats::fork_id(key))
}

/// The zendo sessions of this zendo: the agent sessions and their open forks (FORK-3, FORK-18).
pub fn zendo_ids(app: &App) -> Vec<usize> {
    (0..SESSIONS)
        .chain(app.agent.sides().forks().filter_map(|(_, x)| x.fork()))
        .collect()
}

/// The name of zendo session `id`: of its agent session, or the first words of a fork.
pub fn zendo_name(app: &App, id: usize) -> Option<String> {
    if id < SESSIONS {
        return names::session_name(app, id);
    }
    app.agent
        .sides()
        .forks()
        .find(|(_, x)| x.fork() == Some(id))
        .and_then(|(_, x)| x.name().map(str::to_string))
}
