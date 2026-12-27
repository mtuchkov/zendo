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
use super::land::{Change, Landed, diff_all, land};
use super::meet::{conflicted, meet, verdict};
use super::{Duration, OsStr, Path, Stage, State, git, head, run, with_env};
use crate::atomic;
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
use std::os::unix::ffi::OsStrExt;
use std::{fs, io};

const LIMIT: Duration = Duration::from_secs(30);

/// The pull of `branch` from `origin` into the notes and the stage.
pub(super) fn pull(repo: &Path, locks: &Path, branch: &str) -> Result<(), State> {
    let failed = State::Failed;
    let stage = Stage::of(repo).map_err(failed)?;
    super::killed::clear_killed(repo).map_err(failed)?;
    stage
        .ready()
        .and_then(|()| stage.follow())
        .map_err(failed)?;
    stage.end_pull(locks)?;
    run(repo, &["fetch", "-q", "origin", branch], LIMIT).map_err(State::Offline)?;
    let up = git(
        repo,
        &["rev-parse", "--verify", "FETCH_HEAD^{commit}"],
        LIMIT,
    )
    .map_err(failed)?;
    stage.integrate(locks, &up, HashSet::new())
}

/// The notes that a pull wrote, by their path in the repo.
type Written = HashSet<OsString>;

impl Stage {
    /// A pull that did not end ends first: until it ends, no landed note goes into a commit.
    pub(super) fn end_pull(&self, locks: &Path) -> Result<(), State> {
        self.mark()
            .map_or(Ok(()), |(up, written)| self.integrate(locks, &up, written))
    }

    /// The notes, the branch, the index and the stage get the commit `up` of the remote. `written`
    /// names the notes that this pull wrote before it stopped.
    pub(super) fn integrate(&self, locks: &Path, up: &str, written: Written) -> Result<(), State> {
        let failed = State::Failed;
        let head = head(&self.repo);
        let has = |head: &str| {
            git(
                &self.repo,
                &["merge-base", "--is-ancestor", up, head],
                LIMIT,
            )
            .is_ok()
        };
        if head.as_deref().is_some_and(has) {
            return self
                .pulling(None)
                .and_then(|()| self.conflict_ended())
                .map_err(failed);
        }
        let met = meet(&self.repo, locks, head.as_deref(), up, &written)?;
        if !met.open.is_empty() {
            return Err(self.conflict(locks, up, &met.open.iter().collect::<Vec<_>>()));
        }
        let mark = |note: Option<&OsString>| {
            note.map_or_else(
                || self.pulling(Some((up, &written))),
                |note| self.wrote(note),
            )
        };
        let landed = land(&self.repo, &met.theirs, locks, &written, &mark).map_err(failed)?;
        let both = conflicted(&met.theirs, &landed);
        if !both.is_empty() {
            return Err(self.conflict(locks, up, &both));
        }
        verdict(&landed)?;
        if !landed.contains(&Landed::Wrote) {
            self.pulling(Some((up, &written))).map_err(failed)?;
        }
        let new = match head.as_deref() {
            Some(head) if head != met.base => {
                let ours: Vec<Change> = diff_all(&self.repo, &met.base, head)
                    .map_err(failed)?
                    .into_iter()
                    .filter(|c| !met.theirs_kept.contains(&c.path))
                    .collect();
                self.merge(head, up, &ours).map_err(failed)?
            }
            _ => up.to_string(),
        };
        self.advance(head.as_deref(), &new).map_err(failed)?;
        self.pulling(None)
            .and_then(|()| self.conflict_ended())
            .map_err(failed)
    }

    /// A merge commit of `head` and `up`: the tree of `up` with every change of this branch, which
    /// touch no note of the remote (`brought`); also a backup or a repository inside that the user
    /// committed (B4B-70).
    fn merge(&self, head: &str, up: &str, ours: &[Change]) -> Result<String, String> {
        let index = self.home.join("merge-index");
        let _ = fs::remove_file(&index);
        let env = [("GIT_INDEX_FILE", index.as_os_str())];
        with_env(&self.repo, &["read-tree", up], None, &env, LIMIT)?;
        // `mode id`, a tab, the path; a mode 0 removes the path.
        let entry = |c: &Change| {
            let mode = if c.new.bytes().all(|b| b == b'0') {
                "0"
            } else {
                c.new_mode.as_str()
            };
            [
                format!("{mode} {}\t", c.new).as_bytes(),
                c.path.as_encoded_bytes(),
                b"\0",
            ]
            .concat()
        };
        with_env(
            &self.repo,
            &["update-index", "-z", "--index-info"],
            Some(ours.iter().flat_map(entry).collect()),
            &env,
            LIMIT,
        )?;
        let tree = with_env(&self.repo, &["write-tree"], None, &env, LIMIT)
            .map(|o| String::from_utf8_lossy(&o).trim().to_string());
        let _ = fs::remove_file(&index);
        git(
            &self.repo,
            &[
                "commit-tree",
                &tree?,
                "-p",
                head,
                "-p",
                up,
                "-m",
                "notes: merge the notes of the remote",
            ],
            LIMIT,
        )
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
        git(
            &self.repo,
            &[
                "update-ref",
                "-m",
                "notes: pull",
                &branch,
                new,
                head.unwrap_or(&zeros),
            ],
            LIMIT,
        )
        .map(drop)
    }

    /// The commit of the remote of a pull that did not end, and the notes that it wrote: the
    /// commit on the first line, then each path and a zero byte.
    pub(super) fn mark(&self) -> Option<(String, Written)> {
        let raw = fs::read(self.home.join("pulling")).ok()?;
        let end = raw.iter().position(|b| *b == b'\n').unwrap_or(raw.len());
        let id = String::from_utf8_lossy(&raw[..end]).trim().to_string();
        let names = raw.get(end + 1..).unwrap_or_default();
        let whole = &names[..names
            .iter()
            .rposition(|b| *b == 0)
            .map_or(0, |last| last + 1)];
        let written = whole
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| OsStr::from_bytes(p).to_owned())
            .collect();
        // A mark with no commit (of an older zendo) names no pull.
        let id = git(
            &self.repo,
            &["rev-parse", "-q", "--verify", &format!("{id}^{{commit}}")],
            LIMIT,
        )
        .ok()
        .filter(|_| !id.is_empty())?;
        Some((id, written))
    }

    /// The pull to the commit `up` runs, and wrote the notes of its set (`Some`), or no pull runs
    /// (`None`).
    pub(super) fn pulling(&self, up: Option<(&str, &Written)>) -> Result<(), String> {
        let mark = self.home.join("pulling");
        let done = match up {
            Some((up, written)) => atomic::write(
                &mark,
                [
                    format!("{up}\n").as_bytes(),
                    &written
                        .iter()
                        .flat_map(|p| [p.as_bytes(), b"\0"].concat())
                        .collect::<Vec<u8>>(),
                ]
                .concat(),
            ),
            None => fs::remove_file(&mark).or_else(|e| {
                if e.kind() == ErrorKind::NotFound {
                    Ok(())
                } else {
                    Err(e)
                }
            }),
        };
        done.map_err(|e| format!("{}: {e}", mark.display()))
    }

    /// The note `path` holds the pulled text now: the mark names it, on the disk before the next
    /// write (B4B-100). A kill halfway leaves a part of a name with no zero byte, which `mark` drops.
    fn wrote(&self, path: &OsString) -> Result<(), String> {
        let mark = self.home.join("pulling");
        let add = || -> io::Result<()> {
            let mut file = OpenOptions::new().append(true).open(&mark)?;
            Write::write_all(&mut file, &[path.as_bytes(), b"\0"].concat())?;
            file.sync_data()
        };
        add().map_err(|e| format!("{}: {e}", mark.display()))
    }

    /// A rebase or a merge of the user, or a `HEAD` on no branch, stops the sync with a message: a
    /// commit there would go on no branch, or take the conflict markers (B4B-30, B4B-53).
    pub(super) fn ready(&self) -> Result<(), String> {
        let git_dir = self.home.parent().unwrap_or(&self.home);
        let open = [
            "rebase-merge",
            "rebase-apply",
            "MERGE_HEAD",
            "CHERRY_PICK_HEAD",
            "REVERT_HEAD",
        ]
        .into_iter()
        .find(|d| git_dir.join(d).exists());
        if let Some(open) = open {
            return Err(format!(
                "the notes repo has a rebase or a merge in progress ({open}): end it, and the sync goes on"
            ));
        }
        let detached = head(&self.repo).is_some()
            && git(&self.repo, &["symbolic-ref", "-q", "HEAD"], LIMIT).is_err();
        if detached {
            return Err("the notes repo is on no branch (a detached HEAD): check out its branch, and the sync goes on".into());
        }
        Ok(())
    }
}
