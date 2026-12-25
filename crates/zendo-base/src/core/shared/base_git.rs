//! The command of the base window and the answer of git (FILES-91 to FILES-99): the local branches
//! to choose from, whether a name names a commit, and the fetch of a branch that only `origin` has.
//! Git runs away from the UI loop: the runtime does a `Cmd` and gives its `Answer`. No model
//! lives here.
use crate::core::shared::Ticket;
use std::path::PathBuf;

/// The work of git for the base window, in the checkout `dir` of the repository `root`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// The local branches; the answer returns the ticket of the open of the window (TICKET-4).
    Branches {
        root: PathBuf,
        dir: PathBuf,
        ticket: Ticket,
    },
    Check {
        root: PathBuf,
        dir: PathBuf,
        name: String,
    },
    Fetch {
        root: PathBuf,
        dir: PathBuf,
        name: String,
    },
}

/// What git told for a `Cmd`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Branches {
        ticket: Ticket,
        list: Result<Vec<String>, String>,
    },
    Checked {
        dir: PathBuf,
        name: String,
        found: Found,
    },
    Fetched {
        dir: PathBuf,
        name: String,
        result: Result<(), Unfetched>,
    },
}

/// Why a fetch did not come (FILES-95, FILES-99).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unfetched {
    /// The name is no valid branch name: no fetch ran (FILES-99).
    Invalid,
    /// The error of git (FILES-95).
    Error(String),
}

/// What a name that the user typed names (FILES-93, FILES-94, FILES-99).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// A ref with a commit, by its full name: a local branch, a ref of a remote such as
    /// `origin/main`, or a tag, in this order.
    Commit(String),
    /// A valid branch name that names no ref here: `origin` may have it.
    Missing,
    /// No valid branch name: an option of git, a rev expression, a commit id (FILES-99).
    Invalid,
    /// Git could not check the name: its error (FILES-95).
    Error(String),
}

impl Cmd {
    /// The answer of a command that failed with `error` before git told anything: the failure of
    /// its own kind, so that it takes the place of no other answer.
    pub fn failed(self, error: String) -> Answer {
        match self {
            Cmd::Branches { ticket, .. } => Answer::Branches {
                ticket,
                list: Err(error),
            },
            Cmd::Check { dir, name, .. } => Answer::Checked {
                dir,
                name,
                found: Found::Error(error),
            },
            Cmd::Fetch { dir, name, .. } => Answer::Fetched {
                dir,
                name,
                result: Err(Unfetched::Error(error)),
            },
        }
    }
}
