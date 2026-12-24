//! What a pull meets: the changes of the remote that this branch does not have, and the notes that
//! both changed. A note that both changed is no conflict when it holds the text of the remote now,
//! or when this pull wrote it before it stopped (the edit is on top of the pulled text); else the
//! sync stops (`conflict.rs`, NOTESREP-3).
use super::land::{Change, Landed, diff, holding};
use super::{Duration, Path, State, empty_tree, git};
use std::collections::HashSet;
use std::ffi::OsString;

const LIMIT: Duration = Duration::from_secs(30);

/// The last common commit, the changes of the remote that the notes get, and the paths of the
/// notes that both changed where the merge takes the entry of the remote.
pub(super) struct Met {
    pub(super) base: String,
    pub(super) theirs: Vec<Change>,
    pub(super) theirs_kept: HashSet<OsString>,
    /// The notes that both changed and that do not hold the text of the remote: a conflict.
    pub(super) open: Vec<Change>,
}

/// The changes since the last common commit of `head` and the commit `up` of the remote.
/// `written` names the notes that a stopped pull wrote.
pub(super) fn meet(
    repo: &Path,
    locks: &Path,
    head: Option<&str>,
    up: &str,
    written: &HashSet<OsString>,
) -> Result<Met, State> {
    let failed = State::Failed;
    // Two histories with no common commit (two machines that began the notes repo) start from
    // the empty tree.
    let base = match head.and_then(|head| git(repo, &["merge-base", head, up], LIMIT).ok()) {
        Some(base) => base,
        None => empty_tree(repo).map_err(failed)?,
    };
    let ours = head
        .map_or(Ok(Vec::new()), |head| diff(repo, &base, head))
        .map_err(failed)?;
    let theirs = diff(repo, &base, up).map_err(failed)?;
    let same = |c: &Change| {
        ours.iter()
            .find(|o| o.path == c.path)
            .map(|o| o.new == c.new && o.new_mode == c.new_mode)
    };
    // A note of the list of a stopped pull that this branch changed: the edit is on top of it.
    let both: Vec<&Change> = theirs
        .iter()
        .filter(|c| same(c) == Some(false) && !written.contains(&c.path))
        .collect();
    let holds = holding(repo, &both, locks).map_err(failed)?;
    let open: Vec<Change> = both
        .iter()
        .zip(&holds)
        .filter(|(_, h)| !**h)
        .map(|(c, _)| (*c).clone())
        .collect();
    let theirs_kept = both
        .iter()
        .zip(&holds)
        .filter(|(_, h)| **h)
        .map(|(c, _)| c.path.clone())
        .collect();
    let theirs = theirs.into_iter().filter(|c| same(c).is_none()).collect();
    Ok(Met {
        base,
        theirs,
        theirs_kept,
        open,
    })
}

/// The notes that changed here too, after the check of the land.
pub(super) fn conflicted<'a>(theirs: &'a [Change], landed: &[Landed]) -> Vec<&'a Change> {
    theirs
        .iter()
        .zip(landed)
        .filter(|(_, l)| **l == Landed::Conflict)
        .map(|(c, _)| c)
        .collect()
}

/// The first failure of the land; a note that a write holds keeps the branch where it is until
/// the next interval, with no failure.
pub(super) fn verdict(landed: &[Landed]) -> Result<(), State> {
    if let Some(Landed::Failed(e)) = landed.iter().find(|l| matches!(l, Landed::Failed(_))) {
        return Err(State::Failed(e.clone()));
    }
    match landed.contains(&Landed::Busy) {
        true => Err(State::Behind(
            "a note that zendo writes now gets the pull at the next interval".into(),
        )),
        false => Ok(()),
    }
}
