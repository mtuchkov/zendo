//! A git of the sync that zendo ends at its time limit can leave `.git/index.lock`, and then each
//! later git of the repo fails. zendo removes such a lock only when it knows that its own git made
//! it: right after the kill it records the pid and the state of the lock (its inode, time and
//! size), when the lock came while that git ran; at the next interval it removes the lock only
//! when the lock is still the same. Any other lock stays, and the status shows it (NOTESREP-16,
//! NOTESREP-18).
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The clock of the times of files runs some milliseconds behind the clock of the process.
const SLACK: Duration = Duration::from_millis(100);

fn lock_of(repo: &Path) -> Option<(PathBuf, PathBuf)> {
    let git_dir = repo.join(".git");
    git_dir.is_dir().then(|| (git_dir.join("index.lock"), git_dir.join("zendo/killed-lock")))
}

/// The state of a lock file: its inode, its time in nanoseconds and its size.
fn state(lock: &Path) -> Option<String> {
    let meta = std::fs::symlink_metadata(lock).ok()?;
    Some(format!("{} {}.{} {}", meta.ino(), meta.mtime(), meta.mtime_nsec(), meta.len()))
}

/// zendo ended its git `pid` of `repo`, which started at `started`: a lock of the index that came
/// while it ran is its lock, and its state is recorded.
pub(super) fn killed(repo: &Path, pid: u32, started: SystemTime) {
    let Some((lock, record)) = lock_of(repo) else { return };
    let came = std::fs::symlink_metadata(&lock).and_then(|m| m.modified()).is_ok_and(|t| t + SLACK >= started);
    if let (true, Some(state)) = (came, state(&lock)) {
        let _ = std::fs::create_dir_all(record.parent().unwrap_or(Path::new(".")));
        let _ = crate::atomic::write(&record, format!("{pid} {state}\n"));
    }
}

/// The lock that a git that zendo ended left goes, when it is still the same; the record goes too.
pub(super) fn clear_killed(repo: &Path) -> Result<(), String> {
    let Some((lock, record)) = lock_of(repo) else { return Ok(()) };
    let Ok(text) = std::fs::read_to_string(&record) else { return Ok(()) };
    let recorded = text.trim().split_once(' ').map(|(_, state)| state.to_string());
    if recorded.is_some() && recorded == state(&lock) {
        std::fs::remove_file(&lock).map_err(|e| format!("{}: {e}", lock.display()))?;
    }
    std::fs::remove_file(&record).map_err(|e| format!("{}: {e}", record.display()))
}
