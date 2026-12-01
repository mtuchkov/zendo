//! The agent group, the parent of the components that talk with the agent (COMP-1, COMP-8,
//! COMP-10): the link to the agent process, the chat threads, the terminals of Claude Code, the
//! chat inputs, the message board, the waiting view, and the names and titles that the name model
//! writes. They send each other out-messages, so they have one parent below the root.
use crate::app::{AgentLink, BoardLink, ChatPane, Hold, Terminals, Threads};

/// The models of the agent group.
#[derive(Default)]
pub struct Agent {
    /// The connection to the agent, and the questions for the names of sessions and images.
    pub link: AgentLink,
    /// The chat threads, the transcript cursor, the pinned thread, and the scroll of the chat pane.
    pub threads: Threads,
    /// The Claude Code sessions of the agent sessions, in terminals that zendo owns.
    pub cli: Terminals,
    /// The chat input of each agent session: what goes into its next question (ADR 0011).
    pub chat: ChatPane,
    /// The message board between the sessions (BOARD, ADR 0021); none without a folder.
    pub board: BoardLink,
    /// `ctrl-o` while the chat answers: the session view waits for the end of the turn (HANDOFF-1).
    pub hold: Option<Hold>,
    /// The questions for the names of the agent sessions (NAMES-10).
    pub names: crate::core::names::Names,
    /// The closed floats and the questions for their titles (FLOAT-19).
    pub titles: crate::core::titles::Titles,
}
