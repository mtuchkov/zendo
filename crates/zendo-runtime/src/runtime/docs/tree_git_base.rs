//! Git for the base of the worktree changed view (FILES-91 to FILES-99), away from the UI loop
//! (CORE-1): the local branches to choose from, whether a name names a commit, the fetch of a
//! branch that only `origin` has, and the local `main` made from `origin/main` (FILES-147).
use crate::core::shared::base_git::{Answer, Cmd, Found, Unfetched};
use crate::setup::sync::git;
use crate::text::git_ref;
use std::path::Path;
use std::time::Duration;

/// Git that reads gets this long.
pub(crate) const LIMIT: Duration = Duration::from_secs(5);
/// A fetch goes over the network: it gets longer.
const FETCH: Duration = Duration::from_secs(60);

/// Does a command of the base window: it runs git, so it runs away from the UI loop. The answer
/// is the answer of the window (COMP-6, ADR 0043).
pub fn perform(cmd: Cmd) -> Answer {
    match cmd {
        Cmd::Branches { root, dir, ticket } => Answer::Branches {
            list: branches(&root.join(&dir)),
            ticket,
        },
        Cmd::Check { root, dir, name } => Answer::Checked {
            found: check(&root.join(&dir), &name),
            dir,
            name,
        },
        // The worktrees share the branches of the main checkout; git there takes a relative URL of
        // `origin` from the folder that it names.
        Cmd::Fetch { root, dir, name } => Answer::Fetched {
            result: fetch(&root, &name),
            dir,
            name,
        },
    }
}

/// The local branches of the repository of `dir`, in the order of their names (FILES-91).
pub fn branches(dir: &Path) -> Result<Vec<String>, String> {
    let out = git(
        dir,
        &["for-each-ref", "--format=%(refname:short)", "refs/heads"],
        LIMIT,
    )?;
    Ok(out
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect())
}

/// A valid name of a branch, as git checks the name of a ref, with no expansion such as `@{-1}`:
/// none that git takes for an option, `HEAD`, or a full commit id (FILES-99).
/// The error of git when git itself fails (FILES-95).
fn valid(dir: &Path, name: &str) -> Result<bool, String> {
    let id = name.len() == 40 && name.chars().all(|c| c.is_ascii_hexdigit());
    let ruled_out = name.is_empty() || name.starts_with('-') || name == "HEAD" || id;
    if ruled_out {
        return Ok(false);
    }
    asks(dir, &["check-ref-format", &format!("refs/heads/{name}")])
}

/// A question to git that it answers with its exit code: yes, no (exit code 1 and no message), or
/// the error of git when it fails otherwise, as when it is not a repository or takes too long.
pub(crate) fn asks(dir: &Path, args: &[&str]) -> Result<bool, String> {
    match git(dir, args, LIMIT) {
        Ok(_) => Ok(true),
        Err(e) if e.ends_with("ended with exit status: 1") => Ok(false),
        Err(e) => Err(e),
    }
}

/// What `name` names in the repository of `dir`: only a ref counts, no rev expression (FILES-93,
/// FILES-94, FILES-99).
pub fn check(dir: &Path, name: &str) -> Found {
    match valid(dir, name) {
        Err(e) => return Found::Error(e),
        Ok(false) => return Found::Invalid,
        Ok(true) => {}
    }
    for kind in git_ref::KINDS {
        let full = format!("{kind}{name}");
        match asks(
            dir,
            &["rev-parse", "--verify", "-q", &format!("{full}^{{commit}}")],
        ) {
            Ok(true) => return Found::Commit(full),
            Ok(false) => {}
            Err(e) => return Found::Error(e),
        }
    }
    Found::Missing
}

/// Fetch the branch `name` of `origin` into the local branch of the same name (FILES-94); the
/// error of git when it fails (FILES-95). No file of the checkout, no other ref, no tag and no
/// `FETCH_HEAD` changes (FILES-98).
pub fn fetch(dir: &Path, name: &str) -> Result<(), Unfetched> {
    // The core asks for no fetch of such a name (FILES-99): the base window gives the words.
    if !valid(dir, name).map_err(Unfetched::Error)? {
        return Err(Unfetched::Invalid);
    }
    let spec = format!("refs/heads/{name}:refs/heads/{name}");
    git(
        dir,
        &[
            "fetch",
            "-q",
            "--no-tags",
            "--no-recurse-submodules",
            "--no-write-fetch-head",
            "--refmap=",
            "origin",
            &spec,
        ],
        FETCH,
    )
    .map(drop)
    .map_err(Unfetched::Error)
}

/// Why zendo makes no `main` while a checkout is on the unborn branch `main` (FILES-148).
const UNBORN: &str = "a checkout is on the unborn branch main";

/// Make the local branch `main` at `origin/main`, with `origin/main` as its upstream, in the
/// repository of `dir` (FILES-147): no fetch, no checkout, and no force, so a `main` that is there
/// stays where it is. True when it made `main`; false when `main` was there, as another run made it
/// meanwhile; else the error of git, or why it made none (FILES-148).
pub fn make_main(dir: &Path) -> Result<bool, String> {
    let made = git(dir, &["worktree", "list", "--porcelain"], LIMIT).and_then(|checkouts| {
        // A checkout on the unborn branch `main` would get a `HEAD` from the new `main` with an
        // empty index: `git status` would show each file as a staged deletion.
        if checkouts.lines().any(|l| l == "branch refs/heads/main") {
            return Err(UNBORN.to_string());
        }
        // A run that makes `main` at the same time holds the lock of the ref for a moment: git
        // waits for it, and then finds its `main`.
        git(
            dir,
            &[
                "-c",
                "core.filesRefLockTimeout=4000",
                "branch",
                "--track",
                "main",
                "refs/remotes/origin/main",
            ],
            LIMIT,
        )
    });
    // Whatever failed, a `main` that is there now, as another run made it, is the base.
    match made {
        Ok(_) => Ok(true),
        Err(_) if main_there(dir) => Ok(false),
        Err(e) => Err(e),
    }
}

/// The repository of `dir` has the local branch `main` with a commit.
fn main_there(dir: &Path) -> bool {
    asks(dir, &["rev-parse", "--verify", "-q", "refs/heads/main"]) == Ok(true)
}

#[cfg(test)]
#[path = "tree_git_base_tests.rs"]
mod tests;
