//! The base of the worktree changed view that the user chooses (FILES-91 to FILES-97): the local
//! branches to choose from, whether a name names a commit, and the fetch of a branch that only
//! `origin` has. Git runs away from the UI loop: `runtime::tree_git_base` does an `Ask` and gives its `Answer`.
use super::Tree;
use std::path::{Path, PathBuf};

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

/// The kinds of refs that a typed name can name, in the order in which they count (FILES-93).
pub(crate) const KINDS: [&str; 3] = ["refs/heads/", "refs/remotes/", "refs/tags/"];

/// The name of a ref without its kind, as the user typed it: `refs/heads/topic` is `topic`.
pub fn short(name: &str) -> &str {
    KINDS.iter().find_map(|kind| name.strip_prefix(kind)).unwrap_or(name)
}

/// The commit of a base of the delta whose text the delta reads (WORK-6, WORK-14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rev {
    /// The last commit of a branch, as `main` or `origin/main`.
    Branch(String),
    /// The merge base of `HEAD` and the base of the worktree changed view: the chosen one, or none
    /// for the default (FILES-97).
    MergeBase(Option<String>),
}

/// What the delta learned about its base with a text (WORK-15, WORK-17).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BaseSaid {
    /// The name of the base, as the user knows it: `main`, `origin/main`, `topic`.
    pub base: Option<String>,
    /// Why the base of the worktree is missing: the text is that of git HEAD then (WORK-17).
    pub missing: Option<String>,
    /// Why the base was not read: no text is no new file then (WORK-15, WORK-17).
    pub unread: Option<String>,
}

/// The text of a file at a base of the delta, and what the base was.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AtBase {
    /// The text; none when the commit has no such file.
    pub text: Option<String>,
    pub said: BaseSaid,
}


/// The work of git for the base window, in the checkout `dir` of the repository `root`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Branches { root: PathBuf, dir: PathBuf },
    Check { root: PathBuf, dir: PathBuf, name: String },
    Fetch { root: PathBuf, dir: PathBuf, name: String },
}

/// What git told for an `Ask`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Branches { dir: PathBuf, list: Result<Vec<String>, String> },
    Checked { dir: PathBuf, name: String, found: Found },
    Fetched { dir: PathBuf, name: String, result: Result<(), String> },
}

impl Ask {
    /// The answer of an ask that failed with `error` before git told anything: the failure of its
    /// own kind, so that it takes the place of no other ask.
    pub fn failed(self, error: String) -> Answer {
        match self {
            Ask::Branches { dir, .. } => Answer::Branches { dir, list: Err(error) },
            Ask::Check { dir, name, .. } => Answer::Checked { dir, name, found: Found::Error(error) },
            Ask::Fetch { dir, name, .. } => Answer::Fetched { dir, name, result: Err(error) },
        }
    }
}

/// The message for a name that is no branch (FILES-99).
pub fn no_branch(name: &str) -> String {
    format!("{name} is not a branch")
}

impl Tree {
    /// The base that the user chose for the checkout `dir`, from the repo root (FILES-93).
    pub fn base_of(&self, dir: &Path) -> Option<&str> {
        self.git.bases.get(dir).map(String::as_str)
    }

    /// The user chose the base `name` for the checkout `dir`: none when it was the base already,
    /// else whether the view shows that checkout. Then the view lists its changes again from no
    /// rows, and the caller asks for the scan (FILES-93).
    pub fn set_base(&mut self, dir: PathBuf, name: String) -> Option<bool> {
        let shows = self.changes_dir().as_ref() == Some(&dir);
        if self.base_of(&dir) == Some(name.as_str()) {
            return None;
        }
        self.git.bases.insert(dir, name);
        if !shows {
            return Some(false);
        }
        self.listing.files_mut().clear();
        self.deleted.clear();
        self.drop_changes();
        self.pending = None;
        self.scanned = None;
        Some(true)
    }

    /// The name of the base of the checkout `dir`: the chosen one, else the one that git counted
    /// from last for it (FILES-96, FILES-97).
    pub fn base_name(&self, dir: &Path) -> Option<&str> {
        self.base_of(dir).or_else(|| self.git.known.get(dir).map(String::as_str)).map(short)
    }

    /// The base that the head of the tree names (FILES-96).
    pub fn shown_base(&self) -> Option<&str> {
        self.changes_dir().and_then(|dir| self.base_name(&dir))
    }
}

#[cfg(test)]
#[path = "base_tests.rs"]
mod tests;
