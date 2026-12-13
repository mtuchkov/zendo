//! The command of the base window and the answer of git (FILES-91 to FILES-99): the local branches
//! to choose from, whether a name names a commit, and the fetch of a branch that only `origin` has.
//! Git runs away from the UI loop: `runtime::tree_git_base` does a `Cmd` and gives its `Answer`.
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
        result: Result<(), String>,
    },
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

impl Found {
    /// The kinds of refs that a typed name can name, in the order in which they count (FILES-93).
    pub const KINDS: [&str; 3] = ["refs/heads/", "refs/remotes/", "refs/tags/"];

    /// The name of a ref without its kind, as the user typed it: `refs/heads/topic` is `topic`.
    pub fn short(name: &str) -> &str {
        Self::KINDS
            .iter()
            .find_map(|kind| name.strip_prefix(kind))
            .unwrap_or(name)
    }

    /// The message for a name that is no branch (FILES-99).
    pub fn no_branch(name: &str) -> String {
        format!("{name} is not a branch")
    }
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
                result: Err(error),
            },
        }
    }
}
