//! What the names of the agent sessions tell their parent and the root, and what the agent group
//! asks the threads about the names and hears back (docs/zendo/session-names/session-names.md):
//! base types, so that the groups of the agent and the root read them with no type of a child
//! (ADR 0043, step S6).
use std::time::Instant;

/// What the names tell their parent (NAMES-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NamesOut {
    /// Ask for the name of agent session `n`, Claude session `id`, now.
    Ask { n: usize, id: String },
    /// `name` names Claude session `id`.
    Named { id: String, name: String },
}

/// What the agent group asks the threads about the names of the agent sessions.
#[derive(Debug)]
pub enum NameMsg {
    /// The question for the name of agent session `n`, whose Claude session is `id`, with the
    /// names that the other sessions took, `taken` (NAMES-2, NAMES-17).
    Question {
        n: usize,
        id: String,
        taken: Vec<String>,
    },
    /// The agent sessions with no name, each with its Claude session (NAMES-1).
    Due(Vec<(usize, String)>),
}

/// What the threads tell about the names.
#[derive(Debug)]
pub enum NameOut {
    /// Ask for the name of agent session `n`, whose Claude session is `id`, with `prompt`
    /// (NAMES-15, NAMES-16).
    Ask {
        n: usize,
        id: String,
        prompt: String,
    },
    /// Each agent session whose conversation has something to name: its Claude session, the size
    /// of its conversation, and the start of the turn that runs (NAMES-1, NAMES-10).
    Due(Vec<(usize, String, usize, Option<Instant>)>),
}
