//! The store: what the core knows about the state file (chapter 14 of the zendo book). It keeps
//! the version of the saved part of the model, the hash of the file on the disk, and the
//! conflict with a different writer.
//!
//! It does not know what the text of the file means. Its parent gives the parser with each
//! message, as it gives the board the field, and the store hands on what the parser made.

mod update;

use crate::tea_demo::core::file::{FileText, Hash, Stored};
use crate::tea_demo::core::latest::{Latest, Ticket};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    Loading,
    Ready,
    /// The last write failed; the state stays unsaved (WRITE-3).
    Failed,
    /// The file is not valid; nothing is written until the user asks for a new state (TEA-12).
    Invalid,
    /// The first read failed: the demo does not know what the disk holds, so it writes nothing
    /// until a read succeeds (WRITE-33).
    Unread,
    /// A backup waits, and neither it nor the file holds a valid version: there is nothing to
    /// choose, at the start or after the file of a conflict changed. Nothing is written, and no
    /// message of the user changes that; the user repairs or removes a file by hand, and the
    /// next read looks at both again (WRITE-27, WRITE-26).
    Blocked,
    /// A conflict waits for the choice of the user; nothing is written (WRITE-26). `mine` is the
    /// version of the demo, which the backup `name~` holds (WRITE-19).
    Conflict {
        mine: String,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Msg {
    /// The answer to a read of the file.
    Read {
        ticket: Ticket,
        result: Result<Stored, String>,
    },
    Written {
        version: u64,
        hash: Hash,
    },
    WriteFailed {
        version: u64,
        error: String,
    },
    /// The file changed outside; the runtime wrote nothing and put `mine` into the backup.
    Conflict {
        mine: String,
        disk: FileText,
    },
    /// The watch of the folder saw a change of the file.
    Changed,
    WatchFailed(String),
    /// The file as the choice left it.
    Resolved(Result<FileText, String>),
    /// The saved part of the model changed (WRITE-9).
    Touch,
    /// The user asked for a new state: a file that is not valid may now be written over (TEA-12).
    Unblock,
    /// The user keeps the version of the demo (TEA-14).
    KeepMine,
    /// The user takes the version from outside (TEA-14).
    TakeDisk,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Cmd {
    Read(Ticket),
    Resolve(Resolution),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Resolution {
    /// Write `text` over the version from outside with the hash `base`.
    KeepMine { text: String, base: Option<Hash> },
    /// Keep the file with the hash `base`, which the user saw, and drop the backup that holds
    /// `mine`.
    TakeDisk { mine: String, base: Option<Hash> },
}

/// The sources that the store listens to (SUB-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sub {
    /// The state file changed on the disk (WRITE-16).
    File,
}

/// What happened to the file: facts, not orders. The store does not know who listens; the parent
/// decides which component gets each fact (COMP-3, COMP-7). `T` is what the parser of the parent
/// makes from a valid text.
#[derive(Debug, PartialEq, Eq)]
pub enum Out<T> {
    /// The state of the file is the state now; `outside` when a different program wrote it.
    Loaded {
        state: T,
        outside: bool,
    },
    /// There is no file yet.
    Missing,
    /// The file is not valid; `again` when it was not valid before either.
    Invalid {
        error: String,
        again: bool,
    },
    /// A backup waits, and neither it nor the file is valid: no version to show and none to
    /// choose. `again` when it was so before.
    Blocked {
        again: bool,
    },
    /// The first read failed, with the reason.
    ReadFailed(String),
    WriteFailed(String),
    WatchFailed(String),
    /// The file and the version of the demo differ. `disk_valid` is `None` when the file is gone.
    Conflict {
        mine_valid: bool,
        disk_valid: Option<bool>,
    },
    /// The file changed again while the conflict waits.
    DiskChanged {
        disk_valid: Option<bool>,
    },
    ResolveFailed(String),
    ConflictEnded,
}

#[derive(Debug)]
pub struct Store {
    version: u64,
    written: u64,
    /// The hash of the file that the state of the demo is based on: each write of the saved
    /// state names it (WRITE-13).
    base: Option<Hash>,
    /// The file on the disk as the demo knows it now: its hash, or `None` when there is none.
    /// Reads can overlap with each other and with a write, so only the answer to the latest
    /// ticket writes it (TICKET-2). It is not `base` while a change from outside waits: in a
    /// conflict, or beside unsaved changes.
    disk: Latest<Option<Hash>>,
    state: State,
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
