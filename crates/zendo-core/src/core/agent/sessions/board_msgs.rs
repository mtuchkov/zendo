//! The messages of the board, of the names and of the side chats that the agent group and the
//! runtime tell, built here, so that the agent group names no message of a child of the sessions
//! (COMP-2, COMP-5, step S6).
use super::{Msg, board_link, names, side_chats, terms_io};
use crate::core::shared::agent::{ForkPermission, ForkTold};
use crate::core::shared::board::BoardNews;
use crate::core::shared::items::Told;
use crate::core::shared::session::TermNews;
use std::path::PathBuf;
use std::time::Instant;

/// The message board (ADR 0021).
impl Msg {
    /// The board is in the folder `dir`, for the repository `repo` on the board (ADR 0021).
    pub(in crate::core::agent) fn board_open(dir: PathBuf, repo: String) -> Msg {
        Msg::Board(board_link::Msg::Open { dir, repo })
    }

    /// The user asked a question: the fuse of the board starts again (BOARD-37).
    pub(in crate::core::agent) fn user_asked() -> Msg {
        Msg::Board(board_link::Msg::UserAsked)
    }

    /// The turn of zendo session `n` ended: the initiations that it took land (BOARD-9).
    pub(in crate::core::agent) fn turn_ended(n: usize) -> Msg {
        Msg::Board(board_link::Msg::TurnEnded(n))
    }

    /// zendo quits: no heartbeat stays behind (ADR 0021, BOARD-22).
    pub(in crate::core::agent) fn board_quit() -> Msg {
        Msg::Board(board_link::Msg::Quit)
    }

    /// The posts that session `n` did not see yet, at the time `now` in ms (BOARD-17).
    pub(in crate::core::agent) fn board_context(n: usize, now: u64) -> Msg {
        Msg::Board(board_link::Msg::Context { n, now })
    }
}

/// The names of the agent sessions (NAMES-10).
impl Msg {
    /// Agent session `n` has Claude session `id` without a name, and a conversation that `told`
    /// tells; its turn runs since `busy` (NAMES-1, NAMES-10).
    pub(in crate::core::agent) fn name_check(
        n: usize,
        id: String,
        told: Told,
        busy: Option<Instant>,
        now: Instant,
    ) -> Msg {
        Msg::Names(names::Msg::Check {
            n,
            id,
            told,
            busy,
            now,
        })
    }

    /// The answer of the name model for the Claude session `id`: `open` while the session still
    /// has no name, with the names that other sessions took.
    pub(in crate::core::agent) fn name_answer(
        id: String,
        open: bool,
        taken: Vec<String>,
        answer: String,
    ) -> Msg {
        Msg::Names(names::Msg::Answer {
            id,
            open,
            taken,
            answer,
        })
    }
}

/// The agent and the runtime tell the side chats and the terminals (COMP-6).
impl Msg {
    /// A permission request of the agent of a fork (FORK-10).
    pub(in crate::core::agent) fn fork_permission(permission: ForkPermission) -> Msg {
        Msg::Sides(side_chats::Msg::Permission(Box::new(permission)))
    }

    /// An event of the agent came for the thread `key`: late when its side chat is closed
    /// (ASIDE-2, ASIDE-4).
    pub(in crate::core::agent) fn side_late(key: String) -> Msg {
        Msg::Sides(side_chats::Msg::Late(key))
    }
}

impl From<ForkTold> for Msg {
    fn from(told: ForkTold) -> Self {
        Msg::Sides(side_chats::Msg::Told(told))
    }
}

impl From<TermNews> for Msg {
    fn from(news: TermNews) -> Self {
        Msg::Terms(terms_io::Msg::News(news))
    }
}

impl From<BoardNews> for Msg {
    fn from(news: BoardNews) -> Self {
        Msg::Board(board_link::Msg::News(news))
    }
}
