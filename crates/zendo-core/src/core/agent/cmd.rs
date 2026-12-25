//! The commands of the children of the agent group (COMP-5, COMP-6).

use crate::core::agent::terms_io::TermCmd;
use crate::core::agent::{board_link, chat_input, side_chats};
use crate::core::shared::agent;
use crate::core::shared::agent::Launch;
use crate::core::shared::agent::api::Light;

/// A command of a child of the agent group. The root wraps it in one variant of its `Cmd`, and
/// the runtime answers with the message of the child in the message of the group, so it does not
/// know where the child is in the tree.
#[derive(Debug)]
pub enum Cmd {
    /// A command of the message board for the journal (BOARD, ADR 0021).
    Board(board_link::Cmd),
    /// A question of the side chats about the checkouts of the forks (FORK-7, FORK-10, FORK-19).
    Forks(side_chats::Cmd),
    /// A command of the chat inputs: the files of the `@` suggestions, the file of a chip, the
    /// files that a paste names (CLAUDE-16, CLAUDE-49, CLAUDE-52).
    ChatInput(chat_input::Cmd),
    /// A command for the service of the terminals: the Claude Code sessions and the shells. The
    /// services of the runtime take it, and the terminals hear back in their `News`.
    Term(TermCmd),
    /// Start the process of the agent; the services of the runtime take it (ZENDO-2, ADR 0010).
    Launch(Launch),
    /// A command for the agent process, which the services of the runtime take in its order
    /// (ADR 0008, COMMAND-7).
    Send(agent::Cmd),
    /// The search, the check or a question for the light model; the runtime answers with `LightModel`
    /// (NAMES-15, NAMES-21, REKEY-6).
    Light(Light),
    /// Add the lines of the start to the log of the agent; only a failure answers (TRUST-10,
    /// COMMAND-8); the runtime answers with `LogLines`. It and `Stop` both write into
    /// `.zendo/agent.log`, so they keep their order.
    Log(Vec<String>),
    /// Read what the recap of the first file of `candidates` that needs one takes: its text, and
    /// what git has of it. A candidate: the path from the root of the repository, and the hash of
    /// the text that its recap is of; `auto`: a recap that the user did not ask for (WORK-12). The
    /// runtime answers with `RecapRead`.
    ReadRecap {
        candidates: Vec<(String, Option<String>)>,
        auto: bool,
    },
    /// Send the stop signal to the process group `pgid`, or the kill signal with `force`, and write
    /// it into the log of the agent with what the group runs, `label`; a group that is no
    /// background process gets none (BG-3, BG-9). The runtime answers with `Process`.
    Stop {
        pgid: u32,
        force: bool,
        label: String,
    },
}

/// What the runtime needs of a command of the group, as plain data, so that it names no type of a
/// child (PILLAR-4): the start of the agent, a command for the agent process, and a question to
/// the light model (ADR 0010).
impl Cmd {
    /// The start of the process of the agent that this command asks for (ZENDO-2).
    pub fn launch(&self) -> Option<&Launch> {
        match self {
            Cmd::Launch(launch) => Some(launch),
            _ => None,
        }
    }

    /// The command for the agent process that this command carries (ADR 0008).
    pub fn to_agent(&self) -> Option<&agent::Cmd> {
        match self {
            Cmd::Send(cmd) => Some(cmd),
            _ => None,
        }
    }

    /// The command for the agent process that this command carries, to send it; else the command
    /// itself (ADR 0008).
    pub fn into_agent(self) -> Result<agent::Cmd, Box<Cmd>> {
        match self {
            Cmd::Send(cmd) => Ok(cmd),
            other => Err(Box::new(other)),
        }
    }

    /// The search, the check or the question for the light model that this command carries
    /// (NAMES-15, NAMES-21, REKEY-6).
    pub fn light(&self) -> Option<&Light> {
        match self {
            Cmd::Light(light) => Some(light),
            _ => None,
        }
    }
}

/// A command for the agent process, as a command of the group (ADR 0008).
impl From<agent::Cmd> for Cmd {
    fn from(cmd: agent::Cmd) -> Self {
        Cmd::Send(cmd)
    }
}

/// A search, a check or a question for the light model, as a command of the group (NAMES-15).
impl From<Light> for Cmd {
    fn from(light: Light) -> Self {
        Cmd::Light(light)
    }
}
