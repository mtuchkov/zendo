//! The messages of the writes that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::Msg;
use crate::core::docs::storage;
use crate::core::shared::AfterWrite;
use std::path::PathBuf;

impl Msg {
    /// `step` goes on when the writes of `path` are done.
    pub(in crate::core::docs) fn writes_then(path: PathBuf, step: AfterWrite) -> Msg {
        Msg::Storage(storage::Msg::writes_then(path, step))
    }

    /// A write of the path failed during an exit: zendo stays open this time (WRITE-7).
    pub fn writes_exit_stopped(path: PathBuf) -> Msg {
        Msg::Storage(storage::Msg::writes_exit_stopped(path))
    }

    /// The document was deleted in zendo (S76-16).
    pub fn writes_deleted(path: PathBuf) -> Msg {
        Msg::Storage(storage::Msg::writes_deleted(path))
    }
}
