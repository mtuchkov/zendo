//! The messages of the side chats and the forks, the second row of tabs, that the agent group
//! forwards for the root, built here so that the agent group names no message of the side chats,
//! a child of the sessions (COMP-2, COMP-5, step S6).
//! Each one is written by hand: the search of the code sees a function as an item, not one that a
//! macro writes.
use super::Msg;
use super::side_chats::Msg as Side;
use crate::core::shared::Outgoing;
use crate::core::shared::agent::{ForkParent, SentTexts};
use std::path::PathBuf;
use std::time::Instant;

/// The tabs of the second row (ASIDE, FORK).
impl Msg {
    /// A new side chat of agent session `session`, shown (ASIDE-8, ASIDE-22).
    pub(in crate::core::agent) fn side_open(session: usize) -> Msg {
        Msg::Sides(Side::Open { session })
    }

    /// The fork `id` of agent session `session` as a tab; `show`: it shows (FORK-1, FORK-5).
    pub(in crate::core::agent) fn side_open_fork(session: usize, id: usize, show: bool) -> Msg {
        Msg::Sides(Side::OpenFork { session, id, show })
    }

    /// Show the tab `key` in agent session `session`, or its thread with none (ASIDE-11).
    pub(in crate::core::agent) fn side_show(session: usize, key: Option<String>) -> Msg {
        Msg::Sides(Side::Show { session, key })
    }

    /// The tab after the one that shows in agent session `session`, or before it with `back`.
    pub(in crate::core::agent) fn side_step(session: usize, back: bool) -> Msg {
        Msg::Sides(Side::Step { session, back })
    }

    /// Close the tab `key`; its agent session shows its thread (ASIDE-4, ASIDE-19, FORK-8).
    pub(in crate::core::agent) fn side_close(key: String) -> Msg {
        Msg::Sides(Side::Close(key))
    }

    /// The action `what` at `at`: a second press within the time of the confirm of the one that
    /// waits (ASIDE-8, FORK-18).
    pub(in crate::core::agent) fn side_press(what: String, at: Instant) -> Msg {
        Msg::Sides(Side::Press { what, at })
    }

    /// The action `what` waits for its second press since `at`.
    pub(in crate::core::agent) fn side_pressed(what: String, at: Instant) -> Msg {
        Msg::Sides(Side::Pressed { what, at })
    }
}

/// The questions and the notices of the forks (FORK).
impl Msg {
    /// A notice of a fork for the thread of agent session `session` (FORK-2, FORK-16).
    pub(in crate::core::agent) fn side_tell(session: usize, text: String) -> Msg {
        Msg::Sides(Side::Tell { session, text })
    }

    /// The notices that wait for the thread of agent session `session` go.
    pub(in crate::core::agent) fn side_take_tells(session: usize) -> Msg {
        Msg::Sides(Side::TakeTells(session))
    }

    /// The first question `out` of the tab `key` waits for its fork.
    pub(in crate::core::agent) fn side_forking(key: String, out: Box<Outgoing>) -> Msg {
        Msg::Sides(Side::Forking { key, out })
    }

    /// The first question of the tab `key` leaves it.
    pub(in crate::core::agent) fn side_take_pending(key: String) -> Msg {
        Msg::Sides(Side::TakePending(key))
    }

    /// Fork the session `from` for the tab `key`, with the MCP servers of the thread `servers_of`
    /// (FORK-13, FORK-25).
    pub(in crate::core::agent) fn side_ask_fork(
        key: String,
        from: String,
        servers_of: String,
        read_only: bool,
        last: SentTexts,
    ) -> Msg {
        Msg::Sides(Side::AskFork {
            key,
            from,
            servers_of,
            read_only,
            last,
        })
    }

    /// The agent copied the session `from` for the tab `key` as the answer `ticket`, and told
    /// `told` of its parent (FORK-25).
    pub(in crate::core::agent) fn side_forked(
        key: String,
        ticket: u64,
        from: String,
        told: Option<ForkParent>,
    ) -> Msg {
        Msg::Sides(Side::Forked {
            key,
            ticket,
            from,
            told,
        })
    }

    /// A question goes to the fork of the tab `key`: the first one takes the boundary.
    pub(in crate::core::agent) fn side_bound(key: String) -> Msg {
        Msg::Sides(Side::Bound(key))
    }

    /// The agent of the side chat `key` stopped: its next question forks the session `from`.
    pub(in crate::core::agent) fn side_refork(key: String, from: String) -> Msg {
        Msg::Sides(Side::Refork { key, from })
    }

    /// The session that the next fork of the side chat `key` copies, which goes.
    pub(in crate::core::agent) fn side_take_refork(key: String) -> Msg {
        Msg::Sides(Side::TakeRefork(key))
    }

    /// Ask the runtime for the number of a new fork of agent session `parent`, from `start` up
    /// (FORK-7); the answer names `ticket`.
    pub(in crate::core::agent) fn side_ask_number(parent: usize, start: usize, ticket: u64) -> Msg {
        Msg::Sides(Side::AskNumber {
            parent,
            start,
            ticket,
        })
    }

    /// Ask the runtime which of the checkouts `dirs` has changes that are not committed (FORK-19,
    /// HISTORY-12); the answer names `ticket`.
    pub(in crate::core::agent) fn side_ask_dirty(dirs: Vec<PathBuf>, ticket: u64) -> Msg {
        Msg::Sides(Side::AskDirty { dirs, ticket })
    }
}
