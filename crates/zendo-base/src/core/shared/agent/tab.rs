//! One tab of the second row of the chat pane as a plain fact: a side chat or a fork (ASIDE-9,
//! ASIDE-12, FORK-1). The agent pillar tells it; the root and the view read it.

/// A tab of the second row: a side chat or a fork of an agent session.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tab {
    /// The key of its thread.
    pub key: String,
    /// The text of its tab: `side 1` or the id of the fork, and the first words of its first
    /// question (ASIDE-9).
    pub label: String,
    /// The slot of its own chat input (ASIDE-12).
    pub input: usize,
    /// The zendo session id of a fork; none: a side chat (FORK-1).
    pub fork: Option<usize>,
    /// The first words of its first question (ASIDE-9).
    pub name: Option<String>,
}
