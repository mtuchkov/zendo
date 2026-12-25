//! What the core asks of the service of the terminals (docs/zendo/sessions.md,
//! docs/zendo/terminal): a base type, so that the runtime reads it with no type of a pillar
//! (ADR 0043, step S6).
use super::Command;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// What the model asks of the service of the terminals. `n` is a slot: an agent session, or
/// `shell(i)` for terminal `i`. A size is rows, columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermCmd {
    /// Start the Claude Code session of agent session `n` with the session ID `id` and the
    /// first prompt `prompt`; `env`: the variables of the agents (ENV-1).
    /// `zid`: the zendo session of the slot, whose MCP server it gets (SESSIONS-21, FORK-20).
    Open {
        n: usize,
        zid: usize,
        command: Command,
        env: BTreeMap<String, String>,
        id: String,
        prompt: Option<String>,
        root: PathBuf,
        size: (u16, u16),
    },
    /// Start the shell of terminal `i`; `shell`: its program, `env`: the variables of the agents
    /// for a shell (ENV-5), `home`: its home directory.
    OpenShell {
        i: usize,
        root: PathBuf,
        shell: Option<String>,
        env: BTreeMap<String, String>,
        home: Option<PathBuf>,
        size: (u16, u16),
    },
    /// Input for the program of slot `n`.
    Write {
        n: usize,
        bytes: Vec<u8>,
    },
    /// Paste `text` into the program of slot `n`, bracketed where the program asks for it.
    /// `soft`: without bracketed paste a new line goes as alt-enter. `submit`: then enter.
    Paste {
        n: usize,
        text: String,
        soft: bool,
        submit: bool,
    },
    /// Put `command` into the shell of terminal `i` when its prompt is ready; `run`: and press
    /// `enter`.
    Put {
        i: usize,
        command: String,
        run: bool,
    },
    /// Scroll the screen of slot `n` through the lines that left it.
    Scroll {
        n: usize,
        up: bool,
    },
    Size {
        n: usize,
        size: (u16, u16),
    },
    /// Tell the facts of the terminals as they are now: the quit decides with them. The answer
    /// carries the `ticket` of the ask (TICKET-1).
    Tell {
        ticket: u64,
    },
    StopAll,
}
