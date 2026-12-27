//! The keys of the chat threads, which each layer names: the thread of an agent session, of a side
//! chat and of a fork, the scope of a question about a note that is not saved yet, and the commands
//! `/side`, `/btw` and `/fork` (ASIDE-7, FORK-1, FORK-6).

use crate::core::shared::SESSIONS;
use crate::text::session_ids as ids;

/// The key of the first chat thread.
pub const CHAT_KEY: &str = "(chat)";

/// The scope of a question about the note that is not saved yet.
pub const NEW_KEY: &str = "(new note)";

/// The key of the chat thread of session `n`, from 0.
pub fn session_key(n: usize) -> String {
    if n == 0 {
        CHAT_KEY.into()
    } else {
        format!("(chat {})", n + 1)
    }
}

/// The number of the agent session of the thread `key`; `SESSIONS` for another thread.
pub fn session_of(key: &str) -> usize {
    (0..SESSIONS)
        .find(|n| session_key(*n) == key)
        .unwrap_or(SESSIONS)
}

/// The key of the thread of zendo session `id`: an agent session or a fork (FORK-1).
pub fn key_of_id(id: usize) -> String {
    if id < SESSIONS {
        session_key(id)
    } else {
        fork_key(id)
    }
}

/// The text after `/side` or `/btw` when a question is one of these commands of zendo (ASIDE-7).
pub fn strip_side(q: &str) -> Option<&str> {
    ["/side", "/btw"].iter().find_map(|c| {
        let rest = q.strip_prefix(c)?;
        (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim())
    })
}

/// The text after `/fork` when a question is this command of zendo (FORK-6).
pub fn strip_fork(q: &str) -> Option<&str> {
    let rest = q.strip_prefix("/fork")?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then(|| rest.trim())
}

/// The thread key of side chat `n` of agent session `session`.
pub fn side_key(session: usize, n: usize) -> String {
    format!("(side {session}.{n})")
}

/// The thread key is the one of a side chat.
pub fn is_side(key: &str) -> bool {
    key.starts_with("(side ")
}

/// The thread key of the fork with the zendo session id `id` (FORK-1).
pub fn fork_key(id: usize) -> String {
    format!("(fork {})", ids::show(id))
}

/// The zendo session id of the fork of the thread key `key`.
pub fn fork_id(key: &str) -> Option<usize> {
    ids::parse(key.strip_prefix("(fork ")?.strip_suffix(')')?)
        .filter(|id| ids::fork_of(*id).is_some())
}

/// The thread key is the one of a side chat or of a fork: a tab of the second row.
pub fn is_tab(key: &str) -> bool {
    is_side(key) || fork_id(key).is_some()
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
