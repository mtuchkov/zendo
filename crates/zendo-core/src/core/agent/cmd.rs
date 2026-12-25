//! The commands of the children of the agent group (COMP-5, COMP-6).

use crate::core::agent::terms_io::TermCmd;
use crate::core::agent::{agent_log, background, board_link, chat_input, jobs, link, side_chats};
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
    /// A command of the link: the start of the agent and the commands for it, which the services
    /// of the runtime take, and the search, the check and the questions of the light model, which
    /// the link hears back in its `News` (ADR 0010, NAMES-15, NAMES-21).
    Link(link::Cmd),
    /// A command of the jobs of the agent: the read of the input of a recap, which the jobs hear
    /// back in their `News` (WORK-12).
    Jobs(jobs::Cmd),
    /// The stop or the kill signal to a process group, written into the log of the agent (BG-3,
    /// BG-9). It and `Log` both write into `.zendo/agent.log`, so they keep their order.
    Background(background::Cmd),
    /// Add the lines of the start to the log of the agent; only a failure answers (TRUST-10,
    /// COMMAND-8).
    Log(agent_log::Cmd),
}

/// What the runtime needs of a command of the group, as plain data, so that it names no type of a
/// child (PILLAR-4): the start of the agent, a command for the agent process, and a question to
/// the light model (ADR 0010).
impl Cmd {
    /// The start of the process of the agent that this command asks for (ZENDO-2).
    pub fn launch(&self) -> Option<&Launch> {
        match self {
            Cmd::Link(link::Cmd::StartAgent(launch)) => Some(launch),
            _ => None,
        }
    }

    /// The command for the agent process that this command carries (ADR 0008).
    pub fn to_agent(&self) -> Option<&agent::Cmd> {
        match self {
            Cmd::Link(link::Cmd::Agent(cmd)) => Some(cmd),
            _ => None,
        }
    }

    /// The command for the agent process that this command carries, to send it; else the command
    /// itself (ADR 0008).
    pub fn into_agent(self) -> Result<agent::Cmd, Box<Cmd>> {
        match self {
            Cmd::Link(link::Cmd::Agent(cmd)) => Ok(cmd),
            other => Err(Box::new(other)),
        }
    }

    /// The search, the check or the question for the light model that this command carries
    /// (NAMES-15, NAMES-21, REKEY-6).
    pub fn light(&self) -> Option<&Light> {
        match self {
            Cmd::Link(link::Cmd::Light(light)) => Some(light),
            _ => None,
        }
    }
}

/// A command for the agent process, as a command of the group (ADR 0008).
impl From<agent::Cmd> for Cmd {
    fn from(cmd: agent::Cmd) -> Self {
        Cmd::Link(link::Cmd::Agent(cmd))
    }
}

/// A search, a check or a question for the light model, as a command of the group (NAMES-15).
impl From<Light> for Cmd {
    fn from(light: Light) -> Self {
        Cmd::Link(link::Cmd::Light(light))
    }
}
