//! The commands of the children of the agent group (COMP-5, COMP-6).

use crate::core::terms_io::TermCmd;
use crate::core::{board_link, chat_input, side_chats};

/// A command of a child of the agent group. The root wraps it in one variant of its `Cmd`, and
/// the runtime answers with the message of the child in the message of the group, so it does not
/// know where the child is in the tree.
#[derive(Clone, Debug)]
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
}
