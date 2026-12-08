//! The commit of the sync from a stage: a private work tree of the notes repo in
//! `.git/zendo/stage`, which only the sync writes. zendo copies each changed note into the stage
//! while it holds the shared lock of the writer, and git reads and writes only the stage: no git
//! meets a write in place of a note halfway (ADR 0029, WRITE-17), and no lock of the writer is held
//! while git runs the hooks of the user (B4B-1, B4B-10). The stage shares the index and the commits
//! of the notes repo, so the git of the user sees the notes as committed.
use super::*;
use std::collections::HashSet;
use std::ffi::OsString;

/// The time limit of a git command of the commit.
const LIMIT: Duration = Duration::from_secs(10);

/// Commit the changes inside `dir`, under the locks of zendo of the user (`atomic::user_locks`).
pub fn commit(repo: &Path, dir: &Path, message: &str) -> Result<bool, String> {
    commit_in(repo, dir, message, &crate::atomic::user_locks())
}

/// Commit the changes inside `dir`, with the lock files of zendo in `locks`. Returns true when it
/// made a commit; a conflict or a failure gives its message.
pub fn commit_in(repo: &Path, dir: &Path, message: &str, locks: &Path) -> Result<bool, String> {
    commit_step(repo, dir, message, locks).map_err(|state| match state {
        State::Conflict(e) | State::Failed(e) | State::Offline(e) | State::Busy(e) => e,
        other => format!("{other:?}"),
    })
}

/// The commit of one interval. The stage first follows the index and the notes get what a pull
/// brought and did not land yet; a note that changed here and on another machine stops the sync
/// (`State::Conflict`, NOTESREP-3). Then the changed notes of `dir` go into the stage, each read
/// under the shared lock of zendo, and git adds and commits the stage. A note that waits for what
/// a pull brought stays out of the commit, so that no commit takes its old text over the new one.
/// A note that a write holds longer than the tries of the lock waits for the next commit
/// (WRITE-17, NOTESREP-2); a note that goes away goes from the commit (B4B-11); no path goes on
/// the command line (B4B-12). A backup `name~~` of zendo goes into no commit (WRITE-24, FAIL-7,
/// S73-3): a backup that an earlier commit has stays as it is.
pub(super) fn commit_step(repo: &Path, dir: &Path, message: &str, locks: &Path) -> Result<bool, State> {
    // The copy goes below the stage, never over the notes.
    let rel = dir.strip_prefix(repo).map_err(|_| State::Failed(format!("{} is not inside the notes repo {}", dir.display(), repo.display())))?;
    let stage = Stage::of(repo).map_err(State::Failed)?;
    stage.follow().map_err(State::Failed)?;
    stage.settle(locks)?;
    let waiting: HashSet<PathBuf> = stage.waiting().iter().filter_map(|c| Some(Path::new(&c.path).strip_prefix(rel).ok()?.to_path_buf())).collect();
    super::mirror::mirror(dir, &stage.tree().join(rel), locks, &waiting).map_err(|e| State::Failed(e.to_string()))?;
    commit_stage(&stage, rel, message).map_err(State::Failed)
}

/// Git adds the folder `rel` of the stage and commits.
fn commit_stage(stage: &Stage, rel: &Path, message: &str) -> Result<bool, String> {
    // Literal names: a folder named `a*` is that folder, not a pattern of other folders.
    let rel = if rel.as_os_str().is_empty() { OsStr::new(".") } else { rel.as_os_str() };
    stage.git(&[OsStr::new("--literal-pathspecs"), OsStr::new("add"), OsStr::new("-A"), OsStr::new("--"), rel])?;
    if stage.git(&["diff", "--cached", "--quiet"]).is_ok() {
        return Ok(false);
    }
    stage.git(&["commit", "-q", "-m", message])?;
    // The commit came from the notes as they are: they hold it.
    head(&stage.repo).map_or(Ok(()), |id| stage.mark(&id))?;
    Ok(true)
}

/// The commit of `HEAD`; none before the first commit.
pub(super) fn head(repo: &Path) -> Option<String> {
    git(repo, &["rev-parse", "-q", "--verify", "HEAD^{commit}"], Duration::from_secs(5)).ok().filter(|id| !id.is_empty())
}

/// The stage of a notes repo: the work tree of the git of the sync, the commit that the notes hold
/// (`base`), and the notes that wait for what a pull brought (`settle.rs`).
pub(super) struct Stage {
    pub(super) repo: PathBuf,
    /// `.git/zendo` of the notes repo.
    pub(super) home: PathBuf,
}

impl Stage {
    pub(super) fn of(repo: &Path) -> Result<Self, String> {
        let dot = repo.join(".git");
        let git_dir = if dot.is_dir() { dot } else { PathBuf::from(git(repo, &["rev-parse", "--absolute-git-dir"], LIMIT)?) };
        Ok(Self { repo: repo.to_path_buf(), home: git_dir.join("zendo") })
    }

    /// The work tree of the git of the sync.
    pub(super) fn tree(&self) -> PathBuf {
        self.home.join("stage")
    }

    /// Git in the notes repo with the stage as its work tree.
    pub(super) fn git<S: AsRef<OsStr>>(&self, args: &[S]) -> Result<Vec<u8>, String> {
        self.run_for(args, LIMIT)
    }

    pub(super) fn run_for<S: AsRef<OsStr>>(&self, args: &[S], limit: Duration) -> Result<Vec<u8>, String> {
        let mut tree = OsString::from("--work-tree=");
        tree.push(self.tree());
        let all: Vec<&OsStr> = std::iter::once(tree.as_os_str()).chain(args.iter().map(AsRef::as_ref)).collect();
        run(&self.repo, &all, limit)
    }

    /// The stage gets the content of the index: a new stage gets every file, and a file that the
    /// git of the user changed in the index gets its new content. A file of the stage with the
    /// content of the index stays as it is.
    pub(super) fn follow(&self) -> Result<(), String> {
        std::fs::create_dir_all(self.tree()).map_err(|e| format!("{}: {e}", self.tree().display()))?;
        // No index, nothing to follow; an index that this wrote would stop the first pull of an
        // empty notes repo ("Updating an unborn branch with changes added to the index").
        if !self.home.with_file_name("index").exists() {
            return Ok(());
        }
        // A file whose time alone changed keeps its place in the index, so that it is not written
        // again; a file that differs is written again below.
        let _ = self.git(&["update-index", "-q", "--refresh"]);
        self.git(&["checkout-index", "-a", "-f", "-u"]).map(drop)
    }

    pub(super) fn base(&self) -> Option<String> {
        std::fs::read_to_string(self.home.join("base")).ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    }

    /// The notes hold the commit `id`.
    pub(super) fn mark(&self, id: &str) -> Result<(), String> {
        crate::atomic::write(&self.home.join("base"), format!("{id}\n")).map_err(|e| format!("{}: {e}", self.home.display()))
    }
}

/// The id of the empty tree in the format of the hashes of `repo`.
pub(super) fn empty_tree(repo: &Path) -> Result<String, String> {
    git(repo, &["hash-object", "-t", "tree", "/dev/null"], LIMIT)
}
