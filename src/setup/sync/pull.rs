//! The pull of the sync. Git fetches the branch of the remote; zendo writes what it brought into
//! the notes first (`land`), and only when every note has it does the branch move, by a rebase in
//! the stage. Until then `HEAD` and the index hold the notes as they were: `git status` shows only
//! what the notes hold, and no git of the user can drop a pulled edit (B4B-32). Only the commits of
//! the remote land: a move of `HEAD` by the git of the user lands nothing (B4B-30, B4B-31). A note
//! that changed here and on the remote stops the sync (NOTESREP-3).
use super::land::{Change, Landed, diff, land};
use super::*;

const LIMIT: Duration = Duration::from_secs(30);

/// The pull of `branch` from `origin` into the notes and the stage.
pub(super) fn pull(repo: &Path, locks: &Path, branch: &str) -> Result<(), State> {
    let failed = State::Failed;
    let stage = Stage::of(repo).map_err(failed)?;
    stage.ready().and_then(|()| stage.follow()).map_err(failed)?;
    run(repo, &["fetch", "-q", "origin", branch], LIMIT).map_err(State::Offline)?;
    let up = git(repo, &["rev-parse", "--verify", "FETCH_HEAD^{commit}"], LIMIT).map_err(failed)?;
    let head = head(repo);
    if head.as_ref().is_some_and(|head| git(repo, &["merge-base", "--is-ancestor", &up, head], LIMIT).is_ok()) {
        return Ok(());
    }
    let theirs = brought(repo, head.as_deref(), &up)?;
    let landed = land(repo, &theirs, locks).map_err(failed)?;
    verdict(&theirs, &landed)?;
    stage.pulling(true).map_err(failed)?;
    let moved = match head {
        Some(_) => stage.run_for(&["rebase", "-q", "--autostash", &up], LIMIT),
        None => stage.git(&["reset", "-q", "--hard", &up]),
    };
    let stopped = moved.err().map(|e| stopped(&stage, e));
    stage.pulling(false).map_err(failed)?;
    stopped.map_or(Ok(()), Err)
}

/// The changes of the remote since the last common commit that this branch does not have. A note
/// that both changed to different texts is a conflict.
fn brought(repo: &Path, head: Option<&str>, up: &str) -> Result<Vec<Change>, State> {
    let failed = State::Failed;
    // Two histories with no common commit (two machines that began the notes repo) start from
    // the empty tree, as the rebase does.
    let base = match head.and_then(|head| git(repo, &["merge-base", head, up], LIMIT).ok()) {
        Some(base) => base,
        None => empty_tree(repo).map_err(failed)?,
    };
    let ours = head.map_or(Ok(Vec::new()), |head| diff(repo, &base, head)).map_err(failed)?;
    let theirs = diff(repo, &base, up).map_err(failed)?;
    let same = |c: &Change| ours.iter().find(|o| o.path == c.path).map(|o| o.new == c.new && o.new_mode == c.new_mode);
    let both: Vec<&Change> = theirs.iter().filter(|c| same(c) == Some(false)).collect();
    if !both.is_empty() {
        return Err(conflict(both.iter().map(|c| Path::new(&c.path).display().to_string())));
    }
    Ok(theirs.into_iter().filter(|c| same(c).is_none()).collect())
}

/// A note that changed here stops the sync with its name; else the first failure; a note that a
/// write holds keeps the branch where it is until the next interval, with no failure.
fn verdict(theirs: &[Change], landed: &[Landed]) -> Result<(), State> {
    let both: Vec<String> = theirs.iter().zip(landed).filter(|(_, l)| **l == Landed::Conflict).map(|(c, _)| Path::new(&c.path).display().to_string()).collect();
    if !both.is_empty() {
        return Err(conflict(both.into_iter()));
    }
    if let Some(Landed::Failed(e)) = landed.iter().find(|l| matches!(l, Landed::Failed(_))) {
        return Err(State::Failed(e.clone()));
    }
    match landed.contains(&Landed::Busy) {
        true => Err(State::Behind("a note that zendo writes now gets the pull at the next interval".into())),
        false => Ok(()),
    }
}

fn conflict(names: impl Iterator<Item = String>) -> State {
    State::Conflict(format!("{} changed here and on another machine: merge them in the notes repo (git pull), or give them the text of the other machine", names.collect::<Vec<_>>().join(", ")))
}

/// The rebase of the stage stopped: it goes back, and the notes that both changed are a conflict.
fn stopped(stage: &Stage, error: String) -> State {
    if !stage.rebasing() {
        return State::Failed(error);
    }
    let both = stage.git(&["diff", "--name-only", "--diff-filter=U"]).map(|o| String::from_utf8_lossy(&o).lines().map(str::to_string).collect::<Vec<_>>());
    let _ = stage.git(&["rebase", "--abort"]);
    match both {
        Ok(names) if !names.is_empty() => conflict(names.into_iter()),
        _ => State::Conflict(error),
    }
}

impl Stage {
    /// A rebase of the stage runs: zendo moves the branch now. A kill leaves the mark, and the next
    /// interval ends that rebase (`ready`).
    pub(super) fn pulling(&self, now: bool) -> Result<(), String> {
        let mark = self.home.join("pulling");
        let done = match now {
            true => crate::atomic::write(&mark, ""),
            false => std::fs::remove_file(&mark).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) }),
        };
        done.map_err(|e| format!("{}: {e}", mark.display()))
    }

    fn git_dir(&self) -> &Path {
        self.home.parent().unwrap_or(&self.home)
    }

    fn rebasing(&self) -> bool {
        ["rebase-merge", "rebase-apply"].iter().any(|d| self.git_dir().join(d).exists())
    }

    /// The sync may commit and pull: a rebase of the sync that a kill stopped goes back first. A
    /// rebase or a merge of the user, or a `HEAD` on no branch, stops the sync with a message: a
    /// commit there would go on no branch (B4B-30).
    pub(super) fn ready(&self) -> Result<(), String> {
        if self.home.join("pulling").exists() {
            if self.rebasing() {
                self.git(&["rebase", "--abort"])?;
            }
            self.pulling(false)?;
        }
        let open = ["rebase-merge", "rebase-apply", "MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD"].into_iter().find(|d| self.git_dir().join(d).exists());
        if let Some(open) = open {
            return Err(format!("the notes repo has a rebase or a merge in progress ({open}): end it, and the sync goes on"));
        }
        let detached = head(&self.repo).is_some() && git(&self.repo, &["symbolic-ref", "-q", "HEAD"], LIMIT).is_err();
        if detached {
            return Err("the notes repo is on no branch (a detached HEAD): check out its branch, and the sync goes on".into());
        }
        Ok(())
    }
}
