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

/// A request of the runtime for a file, which the library passes up to its parent (decision D3 of
/// #188).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileRequest {
    /// Open the file `path` of the repository, in the version of the active agent session
    /// (FILES-42).
    OpenFile(PathBuf),
    /// Open the file `path` in its tab, at the line `line` from 1, as a link opens it (TABS-1,
    /// TABS-2, LINK-2).
    OpenInTab { path: PathBuf, line: Option<u32> },
    /// Move the file `old` to `target`, as the title of a closed float does (FLOAT-20): a step of
    /// a unit test of the runtime, which makes the commands of the move wait. The program and the
    /// integration tests have no such request: only the core chooses the paths of a move.
    #[cfg(test)]
    MoveFile { old: PathBuf, target: PathBuf },
}
