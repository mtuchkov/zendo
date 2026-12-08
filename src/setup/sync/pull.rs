//! The pull of the sync. Git fetches the branch of the remote; zendo writes what it brought into
//! the notes, all notes or none (`land`), and then the branch, the index and the stage move to it
//! with no rebase: a fast-forward, or a merge commit that git builds in an index of its own. The
//! sync starts no rebase or merge in the notes repo, so it never has one to abort (B4B-53).
//!
//! Before the first write the mark `.git/zendo/pulling` names the fetched commit. A kill or a held
//! note after it leaves landed notes while the branch waits: each interval first ends that same
//! pull, and commits nothing while it waits, so no landed note goes into a commit as a change of
//! this machine (B4B-50). Only the commits of the remote land: a move of `HEAD` by the git of the
//! user lands nothing (B4B-30, B4B-31). A note that changed here and on the remote stops the sync
//! (NOTESREP-3).
use super::land::{Change, Landed, diff, land};
use super::*;

const LIMIT: Duration = Duration::from_secs(30);

/// The pull of `branch` from `origin` into the notes and the stage.
pub(super) fn pull(repo: &Path, locks: &Path, branch: &str) -> Result<(), State> {
    let failed = State::Failed;
    let stage = Stage::of(repo).map_err(failed)?;
    stage.ready().and_then(|()| stage.follow()).map_err(failed)?;
    if let Some(up) = stage.mark() {
        stage.integrate(locks, &up)?;
    }
    run(repo, &["fetch", "-q", "origin", branch], LIMIT).map_err(State::Offline)?;
    let up = git(repo, &["rev-parse", "--verify", "FETCH_HEAD^{commit}"], LIMIT).map_err(failed)?;
    stage.integrate(locks, &up)
}

impl Stage {
    /// The notes, the branch, the index and the stage get the commit `up` of the remote.
    pub(super) fn integrate(&self, locks: &Path, up: &str) -> Result<(), State> {
        let failed = State::Failed;
        let head = head(&self.repo);
        let has = |head: &str| git(&self.repo, &["merge-base", "--is-ancestor", up, head], LIMIT).is_ok();
        if head.as_deref().is_some_and(has) {
            return self.pulling(None).map_err(failed);
        }
        let (base, ours, theirs) = brought(&self.repo, head.as_deref(), up)?;
        let landed = land(&self.repo, &theirs, locks, || self.pulling(Some(up))).map_err(failed)?;
        verdict(&theirs, &landed)?;
        self.pulling(Some(up)).map_err(failed)?;
        let fast = head.is_none() || base == head.clone().unwrap_or_default();
        let new = if fast { up.to_string() } else { self.merge(head.as_deref().unwrap_or_default(), up, &ours).map_err(failed)? };
        self.advance(head.as_deref(), &new).map_err(failed)?;
        self.pulling(None).map_err(failed)
    }

    /// A merge commit of `head` and `up`: the tree of `up` with the changes of this branch, which
    /// touch no note of the remote (`brought`).
    fn merge(&self, head: &str, up: &str, ours: &[Change]) -> Result<String, String> {
        let index = self.home.join("merge-index");
        let _ = std::fs::remove_file(&index);
        let env = [("GIT_INDEX_FILE", index.as_os_str())];
        with_env(&self.repo, &["read-tree", up], None, &env, LIMIT)?;
        // `mode id`, a tab, the path; a mode 0 removes the path.
        let entry = |c: &Change| {
            let mode = if c.new.bytes().all(|b| b == b'0') { "0" } else { c.new_mode.as_str() };
            [format!("{mode} {}\t", c.new).as_bytes(), c.path.as_encoded_bytes(), b"\0"].concat()
        };
        with_env(&self.repo, &["update-index", "-z", "--index-info"], Some(ours.iter().flat_map(entry).collect()), &env, LIMIT)?;
        let tree = with_env(&self.repo, &["write-tree"], None, &env, LIMIT).map(|o| String::from_utf8_lossy(&o).trim().to_string());
        let _ = std::fs::remove_file(&index);
        git(&self.repo, &["commit-tree", &tree?, "-p", head, "-p", up, "-m", "notes: merge the notes of the remote"], LIMIT)
    }

    /// The index and the stage, then the branch, go to the commit `new`: a kill between the two
    /// leaves the mark, and the next interval ends the move.
    fn advance(&self, head: Option<&str>, new: &str) -> Result<(), String> {
        match head {
            Some(head) => self.git(&["read-tree", "-m", "-u", head, new]),
            None => self.git(&["read-tree", "--reset", "-u", new]),
        }?;
        let branch = git(&self.repo, &["symbolic-ref", "HEAD"], LIMIT)?;
        let zeros = "0".repeat(new.len());
        git(&self.repo, &["update-ref", "-m", "notes: pull", &branch, new, head.unwrap_or(&zeros)], LIMIT).map(drop)
    }

    /// The commit of the remote of a pull that did not end.
    pub(super) fn mark(&self) -> Option<String> {
        let id = std::fs::read_to_string(self.home.join("pulling")).ok()?;
        let id = id.trim();
        // A mark with no commit (of an older zendo) names no pull.
        git(&self.repo, &["rev-parse", "-q", "--verify", &format!("{id}^{{commit}}")], LIMIT).ok().filter(|_| !id.is_empty())
    }

    /// The pull to the commit `up` runs (`Some`), or no pull runs (`None`).
    pub(super) fn pulling(&self, up: Option<&str>) -> Result<(), String> {
        let mark = self.home.join("pulling");
        let done = match up {
            Some(up) => crate::atomic::write(&mark, format!("{up}\n")),
            None => std::fs::remove_file(&mark).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) }),
        };
        done.map_err(|e| format!("{}: {e}", mark.display()))
    }

    /// A rebase or a merge of the user, or a `HEAD` on no branch, stops the sync with a message: a
    /// commit there would go on no branch, or take the conflict markers (B4B-30, B4B-53).
    pub(super) fn ready(&self) -> Result<(), String> {
        let git_dir = self.home.parent().unwrap_or(&self.home);
        let open = ["rebase-merge", "rebase-apply", "MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD"].into_iter().find(|d| git_dir.join(d).exists());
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

/// The last common commit, the changes of this branch since it, and the changes of the remote that
/// this branch does not have. A note that both changed to different texts is a conflict.
fn brought(repo: &Path, head: Option<&str>, up: &str) -> Result<(String, Vec<Change>, Vec<Change>), State> {
    let failed = State::Failed;
    // Two histories with no common commit (two machines that began the notes repo) start from
    // the empty tree.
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
    let theirs = theirs.into_iter().filter(|c| same(c).is_none()).collect();
    Ok((base, ours, theirs))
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
