//! The messages of the logs that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::Msg;
use crate::core::docs::storage;

impl Msg {
    /// The history of `rel` goes; the history of `old` is the history of `new` now.
    pub fn logs_remove(text: String) -> Msg {
        Msg::Storage(storage::Msg::log_gone(text))
    }

    /// The message `Rename` of the logs.
    pub fn logs_rename(old: String, new: String) -> Msg {
        Msg::Storage(storage::Msg::log_renamed(old, new))
    }
}
