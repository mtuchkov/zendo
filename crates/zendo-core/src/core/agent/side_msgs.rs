//! What the root tells the side chats and the forks, the second row of tabs, built by the
//! sessions so that the root names no message of the side chats, a child of the sessions
//! (COMP-2, COMP-5, step S6).
use super::Msg;
use super::sessions;
use crate::core::shared::Outgoing;
use crate::core::shared::agent::SentTexts;
use std::path::PathBuf;
use std::time::Instant;

/// The tabs of the second row (ASIDE, FORK).
impl Msg {
    /// A new side chat of agent session `session`, shown (ASIDE-8, ASIDE-22).
    pub fn side_open(session: usize) -> Msg {
        Msg::Sessions(sessions::Msg::side_open(session))
    }

    /// The fork `id` of agent session `session` as a tab; `show`: it shows (FORK-1, FORK-5).
    pub fn side_open_fork(session: usize, id: usize, show: bool) -> Msg {
        Msg::Sessions(sessions::Msg::side_open_fork(session, id, show))
    }

    /// Show the tab `key` in agent session `session`, or its thread with none (ASIDE-11).
    pub fn side_show(session: usize, key: Option<String>) -> Msg {
        Msg::Sessions(sessions::Msg::side_show(session, key))
    }

    /// The tab after the one that shows in agent session `session`, or before it with `back`.
    pub fn side_step(session: usize, back: bool) -> Msg {
        Msg::Sessions(sessions::Msg::side_step(session, back))
    }

    /// Close the tab `key`; its agent session shows its thread (ASIDE-4, ASIDE-19, FORK-8).
    pub fn side_close(key: String) -> Msg {
        Msg::Sessions(sessions::Msg::side_close(key))
    }

    /// The action `what` at `at`: a second press within the time of the confirm of the one that
    /// waits (ASIDE-8, FORK-18).
    pub fn side_press(what: String, at: Instant) -> Msg {
        Msg::Sessions(sessions::Msg::side_press(what, at))
    }

    /// The action `what` waits for its second press since `at`.
    pub fn side_pressed(what: String, at: Instant) -> Msg {
        Msg::Sessions(sessions::Msg::side_pressed(what, at))
    }
}

/// The questions and the notices of the forks (FORK).
impl Msg {
    /// A notice of a fork for the thread of agent session `session` (FORK-2, FORK-16).
    pub fn side_tell(session: usize, text: String) -> Msg {
        Msg::Sessions(sessions::Msg::side_tell(session, text))
    }

    /// The notices that wait for the thread of agent session `session` go.
    pub fn side_take_tells(session: usize) -> Msg {
        Msg::Sessions(sessions::Msg::side_take_tells(session))
    }

    /// The first question `out` of the tab `key` waits for its fork.
    pub fn side_forking(key: String, out: Box<Outgoing>) -> Msg {
        Msg::Sessions(sessions::Msg::side_forking(key, out))
    }

    /// The first question of the tab `key` leaves it.
    pub fn side_take_pending(key: String) -> Msg {
        Msg::Sessions(sessions::Msg::side_take_pending(key))
    }

    /// Fork the session `from` for the tab `key`, with the MCP servers of the thread `servers_of`;
    /// the side chats keep the ticket of the ask, the session and `last`, the texts that the thread
    /// sent last (FORK-13, FORK-25).
    pub fn side_ask_fork(
        key: String,
        from: String,
        servers_of: String,
        read_only: bool,
        last: SentTexts,
    ) -> Msg {
        Msg::Sessions(sessions::Msg::side_ask_fork(
            key, from, servers_of, read_only, last,
        ))
    }

    /// A question goes to the fork of the tab `key`: the first one takes the boundary.
    pub fn side_bound(key: String) -> Msg {
        Msg::Sessions(sessions::Msg::side_bound(key))
    }

    /// The agent of the side chat `key` stopped: its next question forks the session `from`.
    pub fn side_refork(key: String, from: String) -> Msg {
        Msg::Sessions(sessions::Msg::side_refork(key, from))
    }

    /// The session that the next fork of the side chat `key` copies, which goes.
    pub fn side_take_refork(key: String) -> Msg {
        Msg::Sessions(sessions::Msg::side_take_refork(key))
    }

    /// Ask the runtime for the number of a new fork of agent session `parent`, from `start` up
    /// (FORK-7); the answer names `ticket`.
    pub fn side_ask_number(parent: usize, start: usize, ticket: u64) -> Msg {
        Msg::Sessions(sessions::Msg::side_ask_number(parent, start, ticket))
    }

    /// Ask the runtime which of the checkouts `dirs` has changes that are not committed (FORK-19,
    /// HISTORY-12); the answer names `ticket`.
    pub fn side_ask_dirty(dirs: Vec<PathBuf>, ticket: u64) -> Msg {
        Msg::Sessions(sessions::Msg::side_ask_dirty(dirs, ticket))
    }
}
