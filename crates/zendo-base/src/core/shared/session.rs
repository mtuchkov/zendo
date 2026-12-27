//! What the core knows of the terminals: the command line of an agent, the state of a session, the
//! slots of the terminals, the messages of Claude Code, the facts and the screens that the service of
//! the runtime tells (docs/zendo/sessions.md, ADR 0005). Data only: the process, its pseudo
//! terminal and its threads are the service `session`.
use super::SESSIONS;
use crate::keys::{KeyEvent, KeyModifiers, MouseEventKind};
use std::time::Duration;

mod facts;
mod message;
pub mod output;
mod term_cmd;
mod term_news;
mod term_out;

pub use facts::{Fact, News, Snap};
pub use message::{Message, plain};
pub use term_cmd::TermCmd;
pub use term_news::TermNews;
pub use term_out::{TermOut, TermSaid};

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

/// The mouse over a terminal: what it did, the keys held with it, how far it moved since the press
/// of its button, and the cell under it in the screen of the program with the size of that screen
/// (column, row, width, height), if it is over that screen (TERM-43, TERM-44, TERM-47).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mouse {
    pub kind: MouseEventKind,
    pub mods: KeyModifiers,
    pub moved: (i32, i32),
    pub over: Option<(u16, u16, u16, u16)>,
}

/// A key for the program of slot `n` (SESSIONS-9, TERM-13), one value for the message of the
/// terminals, as `Mouse` is for the mouse. The reason for the wrapper is the coupling of the top
/// modules: the sessions group forwards the key to the terminals through it and so names no type of
/// `keys`, which would tie `core/sessions` to `keys` across two top modules. It removes no
/// dependency: the terminals still name `keys`, since they turn the key into bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TermKey {
    pub n: usize,
    pub key: KeyEvent,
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

/// The terminals: `F5` and four `[>]` (TERM-3).
pub const TERMINALS: usize = 5;

/// The slots of the terminals: the Claude Code sessions of the five agent sessions, then the
/// shells of the five terminals (docs/zendo/terminal/terminal.md): slot `n` of a terminal is
/// `text::terminal::shell(i)`.
pub const SLOTS: usize = SESSIONS + TERMINALS + FORK_SLOTS;

/// The slots of the terminals of the forks, after the terminals (FORK-20).
pub const FORK_SLOTS: usize = 25;

/// Slot `n` holds Claude Code or Codex: of an agent session or of a fork; else a shell.
pub fn agent(n: usize) -> bool {
    !(SESSIONS..SESSIONS + TERMINALS).contains(&n)
}
