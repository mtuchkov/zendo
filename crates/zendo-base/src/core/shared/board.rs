//! The message board as the core knows it (BOARD, ADR 0021): the events of its journal, the state
//! that they fold into, the ids of the sessions and the text of a message. Data and pure rules; the
//! journal on disk, the MCP tools and the watches are the service `board`.

mod cmd;
pub mod compact;
mod deliver;
mod events;
mod news;
mod out;
mod session_info;
mod state;
mod state_posts;
mod watch;

pub use cmd::{BoardAsk, Cmd};
pub use compact::MSG_RETAIN_MS;
pub use deliver::{label, tagged};
pub use events::{Event, How, Kind, Line, Msg, Post, Status};
pub use news::BoardNews;
pub use out::BoardOut;
pub use session_info::SessionInfo;
pub use state::State;
pub use state_posts::{End, HISTORY_MS, Lease, PostState};
pub use watch::BoardWatch;

/// What the screen draws of the link to the board (BOARD-37, VIEW-1): the zendo sessions whose
/// deliveries the fuse holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardView<'a> {
    pub held: &'a [usize],
}

impl BoardView<'_> {
    /// The fuse holds the deliveries to zendo session `n`.
    pub fn holds(&self, n: usize) -> bool {
        self.held.contains(&n)
    }
}

/// The request ids of the questions of the board in a chat: above those of the agent.
pub const BOARD_REQUEST: u64 = 1 << 62;

/// A zendo process that wrote no heartbeat for this long is gone (BOARD-22).
pub const HEARTBEAT_MS: u64 = 5_000;
/// The fuse: this many turns in a row that the board starts without a question of the user
/// (BOARD-37).
pub const FUSE: usize = 10;
