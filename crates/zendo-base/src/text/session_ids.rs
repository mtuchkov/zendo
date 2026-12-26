//! The ids of zendo sessions: `0` to `4` for the agent sessions, and `<parent>-<n>` for the forks of
//! one (FORK-1). The board and its journal keep an id as a number: a fork `p-n` is
//! `(p + 1) * FORKS + n`, so that the journal keeps its form and old entries stay valid.
use crate::core::shared::SESSIONS;

/// The room for the numbers of the forks of one parent.
pub const FORKS: usize = 100;

/// The id of fork `n` of agent session `parent`.
pub fn fork(parent: usize, n: usize) -> usize {
    (parent + 1) * FORKS + n.min(FORKS - 1)
}

/// The parent agent session and the number of fork `id`; none for an agent session.
pub fn fork_of(id: usize) -> Option<(usize, usize)> {
    (id >= FORKS).then(|| (id / FORKS - 1, id % FORKS))
}

/// The id is one of an agent session or of a fork of one.
pub fn known(id: usize) -> bool {
    id < SESSIONS || fork_of(id).is_some_and(|(p, _)| p < SESSIONS)
}

/// The id as the user and the agent see it: `2`, or `0-1`.
pub fn show(id: usize) -> String {
    match fork_of(id) {
        Some((p, n)) => format!("{p}-{n}"),
        None => id.to_string(),
    }
}

/// The id of `text`, `2` or `0-1`; none when it is no id that zendo knows.
pub fn parse(text: &str) -> Option<usize> {
    let id = match text.split_once('-') {
        Some((p, n)) => fork(p.parse().ok()?, n.parse().ok().filter(|n| *n < FORKS)?),
        None => text.parse().ok().filter(|n| *n < SESSIONS)?,
    };
    known(id).then_some(id)
}

/// The inbox of session `n`.
pub fn inbox(n: usize) -> String {
    format!("session:{}", show(n))
}

/// The session of an inbox channel.
pub fn inbox_of(channel: &str) -> Option<usize> {
    parse(channel.strip_prefix("session:")?)
}

/// The owner of a named channel `<owner>/<name>`.
pub fn owner_of(channel: &str) -> Option<usize> {
    parse(channel.split_once('/')?.0)
}

#[cfg(test)]
#[path = "session_ids_tests.rs"]
mod tests;
