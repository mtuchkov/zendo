//! An operation on a file of the repository and why the runtime refused it: the root, the docs
//! group, the library of documents and the runtime name them (FILES-13, FILES-37).
use std::path::PathBuf;

/// An operation on a file of the repository, from the file tree or the notes list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileOp {
    Delete {
        path: PathBuf,
    },
    /// Rename or move: the runtime makes the folder of `target`, and refuses a target that is
    /// there. `done` is the word for the message, "renamed" or "moved"; none for a move that the
    /// model made by itself and shows already.
    Move {
        old: PathBuf,
        target: PathBuf,
        done: Option<&'static str>,
    },
    /// A new file: a markdown note gets `title` in the text of `template`, or alone; a file with
    /// no title is empty. The runtime refuses a path that is there.
    Make {
        path: PathBuf,
        title: Option<String>,
        template: Option<PathBuf>,
    },
    MakeFolder {
        path: PathBuf,
    },
}

/// Why the runtime did not do a file operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A file with the name of the target is there.
    Exists,
    Failed(String),
    /// The backup of `path`, the file or the name that a move takes, waits for the choice of the
    /// user: neither file changes, and `why` names the backup and the step (WRITE-26, S73-1).
    Waits {
        path: PathBuf,
        why: String,
    },
}
