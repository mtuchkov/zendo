//! What the names of the agent sessions tell their parent and the root
//! (docs/zendo/session-names/session-names.md): a base type, so that the groups of the agent and
//! the root read it with no type of a child (ADR 0043, step S6).

/// What the names tell their parent (NAMES-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NamesOut {
    /// Ask for the name of agent session `n`, Claude session `id`, now.
    Ask { n: usize, id: String },
    /// `name` names Claude session `id`.
    Named { id: String, name: String },
}
