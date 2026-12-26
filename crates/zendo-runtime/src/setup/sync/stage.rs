//! The commit of the sync from a stage: a private work tree of the notes repo in
//! `.git/zendo/stage`, which only the sync writes. zendo copies each changed note into the stage
//! while it holds the shared lock of the writer, and git reads and writes only the stage: no git
//! meets a write in place of a note halfway (ADR 0029, WRITE-17), and no lock of the writer is held
//! while git runs the hooks of the user (B4B-1, B4B-10). The stage shares the index and the commits
//! of the notes repo, so the git of the user sees the notes as committed.
use super::{Duration, OsStr, Path, PathBuf, State, git, run};
use crate::atomic;
use std::ffi::OsString;
use std::fs;

/// The time limit of a git command of the commit.
const LIMIT: Duration = Duration::from_secs(10);

/// Commit the changes inside `dir`, under the locks of zendo of the user (`atomic::user_locks`).
pub fn commit(repo: &Path, dir: &Path, message: &str) -> Result<bool, String> {
    commit_in(repo, dir, message, &atomic::user_locks())
}

/// Commit the changes inside `dir`, with the lock files of zendo in `locks`. Returns true when it
/// made a commit; a conflict or a failure gives its message.
pub fn commit_in(repo: &Path, dir: &Path, message: &str, locks: &Path) -> Result<bool, String> {
    commit_step(repo, dir, message, locks).map_err(|state| match state {
        State::Conflict(e)
        | State::Failed(e)
        | State::Offline(e)
        | State::Busy(e)
        | State::Behind(e) => e,
        other => format!("{other:?}"),
    })
}

/// The commit of one interval. A rebase or a merge in the notes repo stops it with a message
/// (`Stage::ready`, B4B-30), and a pull of the sync that did not end ends first (B4B-50). Then the
/// stage follows the index, the changed notes of `dir` go into the stage, each read under the
/// shared lock of zendo, and git adds and commits the stage. A note that a write holds longer than
/// the tries of the lock waits for the next commit (WRITE-17, NOTESREP-2); a note that goes away
/// goes from the commit (B4B-11); no path goes on the command line (B4B-12). A backup `name~~` of
/// zendo goes into no commit (WRITE-24, FAIL-7, S73-3): a backup that an earlier commit has stays
/// as it is.
pub(super) fn commit_step(
    repo: &Path,
    dir: &Path,
    message: &str,
    locks: &Path,
) -> Result<bool, State> {
    // The copy goes below the stage, never over the notes.
    let rel = dir.strip_prefix(repo).map_err(|_| {
        State::Failed(format!(
            "{} is not inside the notes repo {}",
            dir.display(),
            repo.display()
        ))
    })?;
    let stage = Stage::of(repo).map_err(State::Failed)?;
    super::killed::clear_killed(repo).map_err(State::Failed)?;
    stage
        .ready()
        .and_then(|()| stage.follow())
        .map_err(State::Failed)?;
    // A pull that did not end goes first: until it ends, no landed note goes into a commit.
    // While a conflict is open, nothing commits (NOTESREP-3, B4B-111).
    if let Some(told) = stage.open_conflict() {
        return Err(State::Conflict(told));
    }
    stage.end_pull(locks)?;
    super::mirror::mirror(dir, &stage.tree().join(rel), locks)
        .map_err(|e| State::Failed(e.to_string()))?;
    commit_stage(&stage, rel, message).map_err(State::Failed)
}

/// Git adds the folder `rel` of the stage and commits.
fn commit_stage(stage: &Stage, rel: &Path, message: &str) -> Result<bool, String> {
    // Literal names: a folder named `a*` is that folder, not a pattern of other folders.
    let rel = if rel.as_os_str().is_empty() {
        OsStr::new(".")
    } else {
        rel.as_os_str()
    };
    stage.git(&[
        OsStr::new("--literal-pathspecs"),
        OsStr::new("add"),
        OsStr::new("-A"),
        OsStr::new("--"),
        rel,
    ])?;
    if stage.git(&["diff", "--cached", "--quiet"]).is_ok() {
        return Ok(false);
    }
    stage.git(&["commit", "-q", "-m", message]).map(|_| true)
}

/// The commit of `HEAD`; none before the first commit.
pub(super) fn head(repo: &Path) -> Option<String> {
    git(
        repo,
        &["rev-parse", "-q", "--verify", "HEAD^{commit}"],
        Duration::from_secs(5),
    )
    .ok()
    .filter(|id| !id.is_empty())
}

/// The stage of a notes repo: the work tree of the git of the sync in `.git/zendo`.
pub(super) struct Stage {
    pub(super) repo: PathBuf,
    /// `.git/zendo` of the notes repo.
    pub(super) home: PathBuf,
}

impl Stage {
    pub(super) fn of(repo: &Path) -> Result<Self, String> {
        let dot = repo.join(".git");
        let git_dir = if dot.is_dir() {
            dot
        } else {
            PathBuf::from(git(repo, &["rev-parse", "--absolute-git-dir"], LIMIT)?)
        };
        Ok(Self {
            repo: repo.to_path_buf(),
            home: git_dir.join("zendo"),
        })
    }

    /// The work tree of the git of the sync.
    pub(super) fn tree(&self) -> PathBuf {
        self.home.join("stage")
    }

    /// Git in the notes repo with the stage as its work tree.
    pub(super) fn git<S: AsRef<OsStr>>(&self, args: &[S]) -> Result<Vec<u8>, String> {
        self.run_for(args, LIMIT)
    }

    pub(super) fn run_for<S: AsRef<OsStr>>(
        &self,
        args: &[S],
        limit: Duration,
    ) -> Result<Vec<u8>, String> {
        let mut tree = OsString::from("--work-tree=");
        tree.push(self.tree());
        // No ignore rule of the user hides a note: a global `*~` matches the scratchpad `~`
        // (B4B-72). The ignore files of the notes repo still count.
        let fixed = ["-c", "core.excludesFile=/dev/null"].map(OsStr::new);
        let all: Vec<&OsStr> = fixed
            .into_iter()
            .chain([tree.as_os_str()])
            .chain(args.iter().map(AsRef::as_ref))
            .collect();
        run(&self.repo, &all, limit)
    }

    /// The stage gets the content of the index: a new stage gets every file, a file that the git
    /// of the user changed in the index gets its new content, and a file that the index does not
    /// have goes. A file of the stage with the content of the index stays as it is.
    pub(super) fn follow(&self) -> Result<(), String> {
        fs::create_dir_all(self.tree()).map_err(|e| format!("{}: {e}", self.tree().display()))?;
        // No index, nothing to follow: a notes repo with no commit gets no index here.
        if !self.home.with_file_name("index").exists() {
            return Ok(());
        }
        // A file whose time alone changed keeps its place in the index, so that it is not written
        // again; a file that differs is written again below.
        let _ = self.git(&["update-index", "-q", "--refresh"]);
        self.git(&["checkout-index", "-a", "-f", "-u"])?;
        // A file of the stage that the index left (a reset of the user) would stop the next move
        // of the branch; the mirror copies the notes of the folder again (B4B-52).
        self.git(&["clean", "-f", "-d", "-q"]).map(drop)
    }
}

/// The id of the empty tree in the format of the hashes of `repo`.
pub(super) fn empty_tree(repo: &Path) -> Result<String, String> {
    git(repo, &["hash-object", "-t", "tree", "/dev/null"], LIMIT)
}
