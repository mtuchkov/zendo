//! What the root knows for the rows after the items of a thread of the chat (MODEL-7): the agent
//! group lays the rows from it, with its threads, its link and its terminals (VIEW-8, KEYMAP-11,
//! SESSIONS-20).
use std::time::Instant;

/// The facts of the root for the rows after the items of a thread: the agent group lays them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AfterFacts {
    /// What the chat says before the first question about the scope of the thread.
    pub empty: Vec<String>,
    /// The name of Claude Code in the row of its session (SESSIONS-20).
    pub cli: String,
    /// The terminal of the agent session of the chat.
    pub slot: usize,
    /// The name of the key that shows the session, when the keymap has one (KEYMAP-11).
    pub handoff_key: Option<String>,
    /// The name of the agent program, in the row while it starts.
    pub agent: String,
    /// The last edit of the text: the spinner of the start of the agent turns since then (VIEW-8).
    pub last_edit: Option<Instant>,
}
