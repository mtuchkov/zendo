//! One tab of the second row of the chat pane as a plain fact: a side chat or a fork (ASIDE-9,
//! ASIDE-12, FORK-1). The agent pillar tells it; the root and the view read it.
use std::time::Duration;

/// The most side chats, and the most forks, of one agent session (ASIDE-22).
pub const MOST_TABS: usize = 5;

/// The time in which the second press of an action confirms it while a checkout has changes that
/// are not committed (FORK-19, HISTORY-12).
pub const TAB_CONFIRM: Duration = Duration::from_secs(5);

/// What the tab row draws of the side chats of an agent session (ASIDE-9, VIEW-1): its tabs as
/// facts, in their order, and the key of the tab that shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SidesView<'a> {
    pub tabs: Vec<Tab>,
    pub shown: Option<&'a str>,
}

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
