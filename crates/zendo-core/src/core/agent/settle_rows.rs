//! The rows that the chat shows (MODEL-7, VIEW-4, HANDOFF-1): the root asks with a message and the
//! facts of its screen, and the transcript lays the rounds (`transcript/rounds.rs`).
use super::Msg;
use super::conversation;

impl Msg {
    /// A cycle of the thread `key` at `width`: its rows follow the width, and a part of its
    /// guessed items is counted (MODEL-7, VIEW-4).
    pub fn transcript_fit(key: String, width: usize) -> Msg {
        Msg::Conversation(conversation::Msg::transcript_fit(key, width))
    }

    /// The thread `key` is laid again `width` wide when its rows are of another width, or while
    /// the transcript holds its rows (`hold`) (MODEL-7, PANES-51).
    pub fn transcript_refit(key: String, width: usize, hold: bool) -> Msg {
        Msg::Conversation(conversation::Msg::transcript_refit(key, width, hold))
    }

    /// Lay the items of the window of the thread `key`, `w` wide, in a view of `h` rows, and of a
    /// screen around it, until no row moves (LAYOUT-3, PANES-58, PANES-60).
    pub fn settle_window(key: String, (w, h): (usize, usize)) -> Msg {
        Msg::Conversation(conversation::Msg::settle_window(key, (w, h)))
    }

    /// Lay the items of the last `h` rows of the thread `key`, until no row moves (HANDOFF-1).
    pub fn settle_tail(key: String, h: usize) -> Msg {
        Msg::Conversation(conversation::Msg::settle_tail(key, h))
    }
}

#[cfg(test)]
#[path = "settle_rows_tests.rs"]
mod tests;
