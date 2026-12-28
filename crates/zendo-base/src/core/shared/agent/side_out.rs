//! What the side chats and the forks tell their parent (ASIDE, FORK): a base type, so that the
//! groups of the agent read it with no type of a child (ADR 0043, step S6).
use super::ForkCmd;
use crate::core::shared::Outgoing;
use std::path::PathBuf;

/// What the side chats tell their parent.
#[derive(Debug)]
pub enum SideOut {
    /// A new tab with its chat input.
    Opened {
        key: String,
        input: usize,
    },
    /// The agent session has the most tabs of that kind (ASIDE-22).
    Full,
    /// The tab went, and the slot of its chat input with it (ASIDE-12).
    Closed {
        input: usize,
    },
    Tells(Vec<String>),
    Pending(Box<Outgoing>),
    /// The boundary of the first question of a fork (ASIDE-3, FORK-11).
    Boundary(String),
    Refork(String),
    /// The press confirms the action that waited.
    Again,
    /// A question about the checkouts of the forks for the runtime (COMP-6).
    Ask(ForkCmd),
    /// The number of the new fork for the action that waits with `ticket`; none: no number is left.
    Number {
        n: Option<usize>,
        ticket: u64,
    },
    /// The first checkout with changes that are not committed, for the action that waits with
    /// `ticket`; none: no checkout has them.
    Dirty {
        dirty: Option<PathBuf>,
        ticket: u64,
    },
    /// The answer `option` to the permission `request` of the agent: the edit stays in the worktree
    /// of the fork and goes at once (FORK-10, ASK-1).
    Allow {
        request: u64,
        option: Option<String>,
    },
    /// The edit goes outside the worktree of the fork: the question `request` for the user in the
    /// thread `key`, with the title and the choices of the agent, each its id and name (FORK-10,
    /// ASK-2).
    Outside {
        key: String,
        request: u64,
        title: String,
        choices: Vec<(String, String)>,
    },
    /// The question `ticket` about the checkouts failed: the action that waits for it waits no
    /// more (FAIL-1, TICKET-1).
    Failed {
        ticket: u64,
    },
    /// The fork of the session `from` for the tab `key`, as the side chats asked it with `ticket`
    /// (ASIDE-1, TICKET-1, FORK-25).
    Fork {
        key: String,
        from: String,
        servers_of: String,
        read_only: bool,
        ticket: u64,
    },
    /// The copy that came for the tab `key` is the one that it asked for last: it opens.
    ForkCame(String),
    /// The copy that came for the last ask of the tab `key` is of another session than the one
    /// that the tab asked to copy: it does not open (FORK-25).
    ForkOfOther(String),
    /// The event of the thread `key` came after the user closed its side chat: it does not show,
    /// and the agent gets *no* to each of its requests (ASIDE-2, ASIDE-4).
    Late(String),
}
