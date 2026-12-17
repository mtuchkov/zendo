//! What the core knows of the terminals: the command line of an agent, the state of a session, the
//! slots of the terminals, the messages of Claude Code, the facts and the screens that the service of
//! the runtime tells (docs/zendo/sessions.md, ADR 0005). Data only: the process, its pseudo
//! terminal and its threads are the service `session`.
use std::time::Duration;

mod facts;
mod message;
pub mod output;

pub use facts::{Fact, News, Snap};
pub use message::{Message, plain};

/// The command line of the agent: the program and the arguments before the session ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    /// Claude Code: it gets the options of Claude Code, the hooks and the MCP server of the zendo
    /// session. Another tool gets none of them (CODEXCLI-2).
    pub claude: bool,
    /// Codex: whether it gets the hooks of zendo in this run (CODEXCLI-5); none: not Codex.
    pub codex: Option<bool>,
}

/// The state of a running Claude Code session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Works,
    /// Waits for an answer or a permission of the user.
    Waits,
    /// The turn ended.
    Idle,
}

impl State {
    pub fn word(self) -> &'static str {
        match self {
            State::Works => "works",
            State::Waits => "waits",
            State::Idle => "idle",
        }
    }
}

/// The time to quit again after the question (SESSIONS-19).
pub const QUIT_AGAIN: Duration = Duration::from_secs(5);
