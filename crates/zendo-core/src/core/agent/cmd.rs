//! The commands of the children of the agent group (COMP-5, COMP-6).

use crate::core::agent::terms_io::TermCmd;
use crate::core::agent::{agent_log, background, board_link, chat_input, jobs, link, side_chats};
#[cfg(test)]
use crate::core::shared::agent;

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

/// The command for the agent process that a command of the group carries, for the tests of the
/// root: they check what the root sends to the agent (a prompt, a fork, a forget), and name no type
/// of the link, a child of the group (COMP-2, COMP-4).
#[cfg(test)]
impl Cmd {
    /// The command for the agent process that this command carries (ADR 0008).
    pub fn to_agent(&self) -> Option<&agent::Cmd> {
        match self {
            Cmd::Link(link::Cmd::Agent(cmd)) => Some(cmd),
            _ => None,
        }
    }
}
