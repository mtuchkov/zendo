//! The commands of the children of the agent group (COMP-5, COMP-6).

use crate::core::terms_io::TermCmd;
use crate::core::{board_link, chat_input, jobs, link, side_chats};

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
}
