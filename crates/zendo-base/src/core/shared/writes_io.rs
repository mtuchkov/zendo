//! The plain data of the commands of the writes of documents and of the news that the runtime
//! answers (WRITE-13, COMP-6). The runtime writes; the writes decide. No model lives here.
use crate::core::shared::BaseHash;
use crate::text::shared::Shared;
use std::path::PathBuf;

/// A command of the writes, which the runtime does (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Write `body` to the document `path` if the file is still the base `base`: its text, or the
    /// hash of its bytes (none: no file); else answer with what it holds, and write nothing
    /// (WRITE-10, WRITE-13, WRITE-15). `queued`: the core built `body` on the body of the write of
    /// the path before it, which still waits or runs, and not on the file (WRITE-2). `new`: a new
    /// note, which a file that is there does not take (NOTE-35).
    Write {
        path: PathBuf,
        body: Shared,
        base: Option<BaseHash>,
        queued: bool,
        new: bool,
    },
}

/// What the runtime tells the writes: the root gives it on through the docs group (COMP-6).
#[derive(Debug)]
pub enum News {
    /// The write of the document `path` ended: the text that the file holds now, or the failure
    /// (WRITE-3). `request`: the number of the last request of the path that the write stood for,
    /// counted as `Ended` counts them; 0 when the writer of the runtime did not tell it (WRITE-2,
    /// S76-21).
    Written {
        path: PathBuf,
        result: Result<Shared, String>,
        request: u64,
    },
    /// The writer of the runtime ended the writes of `path` up to its request `done`, counted from
    /// the start, with the requests that a later one took the place of (WRITE-2, S76-21).
    Ended { path: PathBuf, done: u64 },
    /// The file `path` holds `disk`, which no request of the model made: the write did not run
    /// (WRITE-10, WRITE-12).
    Outside { path: PathBuf, disk: String },
    /// A new note did not take the file `asked` that is there: the runtime wrote it to `at`, the
    /// next free name beside it (NOTE-35).
    Placed { asked: PathBuf, at: PathBuf },
    /// The write of `path` met a backup that waits for the choice of the user: nothing is written
    /// (WRITE-26).
    Waits { path: PathBuf },
}

impl News {
    /// The answer of a write of the document `path` with no number of its request: the writer of
    /// the runtime tells the number when it gives the answer on (WRITE-2, S76-21).
    pub fn written(path: PathBuf, result: Result<Shared, String>) -> News {
        News::Written {
            path,
            result,
            request: 0,
        }
    }
}
