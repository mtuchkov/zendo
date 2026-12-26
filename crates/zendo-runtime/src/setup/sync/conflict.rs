//! A conflict of the sync (NOTESREP-3): a note changed here and on another machine. The sync
//! keeps the text of this machine of each such note in the repo, read under the lock of the
//! writer (git never reads the note), in a commit of `refs/zendo/conflicts` that no branch has
//! and that each new conflict extends, so that git keeps every such text (B4B-110). The message is
//! in `.git/zendo/conflict` while the conflict is open: no interval commits, also after an
//! offline interval or a restart (B4B-111). It names each note with commands that show its two
//! texts by their ids, which a shell runs whatever the name is (B4B-101, FAIL-6).
use super::land::{Change, here};
use super::{Duration, Path, PathBuf, Stage, State, fed, git, with_env};
use crate::atomic;
use std::ffi::OsString;
use std::fs;
use std::io::ErrorKind;

const LIMIT: Duration = Duration::from_secs(30);
const REF: &str = "refs/zendo/conflicts";

/// The message of the conflict that is open in `repo`, if one is.
pub(super) fn open_conflict(repo: &Path) -> Option<String> {
    Stage::of(repo).ok()?.open_conflict()
}

/// Offline, the conflict of `repo` ends when the notes hold what the last pull fetched (`recheck`).
pub(super) fn recheck(repo: &Path, locks: &Path) {
    if let Ok(stage) = Stage::of(repo) {
        let _ = stage
            .ready()
            .and_then(|()| stage.follow())
            .map(|()| stage.recheck(locks));
    }
}

/// With no remote, the notes stay on this machine as they are. A pull that a kill stopped ends
/// first with no network, as online: the branch takes its commit, so the notes that it wrote are
/// no changes of this machine (B4B-180), and a note that changed here and there is a conflict,
/// which stays until the note holds the text of the other machine (B4B-200). Then an open
/// conflict ends, and the edits here go into the next commit (B4B-131, B4B-160).
pub(super) fn no_remote(repo: &Path, locks: &Path) -> Result<(), State> {
    let stage = Stage::of(repo).map_err(State::Failed)?;
    if stage.mark().is_some() {
        stage
            .ready()
            .and_then(|()| stage.follow())
            .map_err(State::Failed)?;
        stage.end_pull(locks)?;
    }
    stage.conflict_ended().map_err(State::Failed)
}

impl Stage {
    fn conflict_file(&self) -> PathBuf {
        self.home.join("conflict")
    }

    pub(super) fn open_conflict(&self) -> Option<String> {
        self.read_conflict().map(|(_, told)| told)
    }

    /// The commit of the remote of the open conflict, and its message.
    fn read_conflict(&self) -> Option<(Option<String>, String)> {
        let text = fs::read_to_string(self.conflict_file())
            .ok()
            .filter(|text| !text.is_empty())?;
        match text.split_once('\n') {
            Some((up, told)) if !up.is_empty() && up.bytes().all(|b| b.is_ascii_hexdigit()) => {
                Some((Some(up.to_string()), told.to_string()))
            }
            _ => Some((None, text)),
        }
    }

    /// With no network, the open conflict ends when the notes no longer conflict with the commit
    /// of the remote that the last pull fetched: the notes and the branch get it as a pull does
    /// (B4B-131). Each other result of that pull is the result.
    pub(super) fn recheck(&self, locks: &Path) -> Result<(), State> {
        // A pull that a kill stopped ends first, with the notes that it wrote, as online (B4B-160).
        self.end_pull(locks)?;
        match self.read_conflict() {
            Some((Some(up), _)) => self.integrate(locks, &up, Default::default()),
            _ => Ok(()),
        }
    }

    /// The conflict ends: the notes hold what the pull brought.
    pub(super) fn conflict_ended(&self) -> Result<(), String> {
        match fs::remove_file(self.conflict_file()) {
            Err(e) if e.kind() != ErrorKind::NotFound => {
                Err(format!("{}: {e}", self.conflict_file().display()))
            }
            _ => Ok(()),
        }
    }

    /// The notes `both` changed here and in the commit `up` of the remote: their texts here go
    /// into the repo, and the conflict opens with a message that names each note. The file of the
    /// conflict holds `up` on its first line, then the message.
    pub(super) fn conflict(&self, locks: &Path, up: &str, both: &[&Change]) -> State {
        let kept: Vec<Result<Option<(String, String)>, String>> =
            both.iter().map(|c| self.keep(locks, &c.path)).collect();
        let saved = self.save(both, &kept);
        let lines: Vec<String> = both
            .iter()
            .zip(&kept)
            .map(|(c, mine)| self.line(c, mine))
            .collect();
        let lost = saved
            .err()
            .map(|e| {
                format!(
                    " The texts here are not in the repo ({e}): save them under other names first."
                )
            })
            .unwrap_or_default();
        let told = format!(
            "{} changed here and on another machine. {}.{lost} The sync goes on when each note holds the text of the other machine, or is gone where it deleted it; then add the edit of this machine again.",
            both.iter()
                .map(|c| shown(&c.path))
                .collect::<Vec<_>>()
                .join(", "),
            lines.join("; ")
        );
        match atomic::write(&self.conflict_file(), format!("{up}\n{told}")) {
            Ok(()) => State::Conflict(told),
            Err(e) => State::Conflict(format!("{told} ({}: {e})", self.conflict_file().display())),
        }
    }

    /// The text here of the note `path` as a blob of the repo: its git mode and its id; none
    /// when the note is not here.
    fn keep(&self, locks: &Path, path: &OsString) -> Result<Option<(String, String)>, String> {
        let Some((mode, bytes)) = here(&self.repo, locks, path).map_err(|e| e.to_string())? else {
            return Ok(None);
        };
        let id = fed(
            &self.repo,
            &["hash-object", "-w", "--stdin"],
            Some(bytes),
            LIMIT,
        )?;
        Ok(Some((
            mode.to_string(),
            String::from_utf8_lossy(&id).trim().to_string(),
        )))
    }

    /// The kept texts go into a commit of `refs/zendo/conflicts` on top of the last one, when they
    /// are not in it already.
    fn save(
        &self,
        both: &[&Change],
        kept: &[Result<Option<(String, String)>, String>],
    ) -> Result<(), String> {
        let entries: Vec<u8> = both
            .iter()
            .zip(kept)
            .filter_map(|(c, k)| Some((c, k.as_ref().ok()?.as_ref()?)))
            .flat_map(|(c, (mode, id))| {
                [
                    format!("{mode} {id}\t").as_bytes(),
                    c.path.as_encoded_bytes(),
                    b"\0",
                ]
                .concat()
            })
            .collect();
        if entries.is_empty() {
            return Ok(());
        }
        let index = self.home.join("conflict-index");
        let _ = fs::remove_file(&index);
        let env = [("GIT_INDEX_FILE", index.as_os_str())];
        with_env(
            &self.repo,
            &["update-index", "-z", "--index-info"],
            Some(entries),
            &env,
            LIMIT,
        )?;
        let tree = with_env(&self.repo, &["write-tree"], None, &env, LIMIT)
            .map(|o| String::from_utf8_lossy(&o).trim().to_string());
        let _ = fs::remove_file(&index);
        let tree = tree?;
        // No ref is an empty list; a git that fails is a failure, never "no ref" (B4B-130).
        let refs = git(
            &self.repo,
            &["for-each-ref", "--format=%(refname) %(objectname)", REF],
            LIMIT,
        )?;
        let last = refs
            .lines()
            .find_map(|line| line.strip_prefix(REF)?.strip_prefix(' '))
            .map(str::to_string);
        if let Some(last) = &last
            && git(
                &self.repo,
                &["rev-parse", "--verify", &format!("{last}^{{tree}}")],
                LIMIT,
            )? == tree
        {
            return Ok(());
        }
        let parent: Vec<&str> = last.iter().flat_map(|last| ["-p", last.as_str()]).collect();
        let args: Vec<&str> = ["commit-tree", &tree]
            .into_iter()
            .chain(parent)
            .chain([
                "-m",
                "notes: the texts of this machine in a conflict of the sync",
            ])
            .collect();
        let commit = git(&self.repo, &args, LIMIT)?;
        // With the value that this read: a ref that changed since is not replaced.
        let old = last.unwrap_or_else(|| "0".repeat(commit.len()));
        git(&self.repo, &["update-ref", REF, &commit, &old], LIMIT).map(drop)
    }

    /// What the message says of one note: what the other machine did, and the commands that show
    /// the text there and the text here.
    fn line(&self, change: &Change, mine: &Result<Option<(String, String)>, String>) -> String {
        let show = |id: &str| {
            format!(
                "`git -C {} cat-file blob {id}`",
                quoted(&self.repo.display().to_string())
            )
        };
        let there = match change.new.bytes().all(|b| b == b'0') {
            true => "the other machine deleted it".to_string(),
            false => format!("the text of the other machine: {}", show(&change.new)),
        };
        let here = match mine {
            Ok(Some((_, id))) => format!("the text here: {}", show(id)),
            Ok(None) => "it is gone here".to_string(),
            Err(e) => format!("the text here is not kept ({e}): save it under another name first"),
        };
        format!("{}: {there}; {here}", shown(&change.path))
    }
}

/// A path for the message: a name that is not UTF-8 says so, and the commands of the message
/// need no name.
fn shown(path: &OsString) -> String {
    match path.to_str() {
        Some(name) => name.to_string(),
        None => format!("{} (a name that is not UTF-8)", path.to_string_lossy()),
    }
}

/// `text` as one word of a shell: in single quotes, with each quote of the text closed and opened.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}
