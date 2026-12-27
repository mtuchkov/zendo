//! A git of the sync that zendo ends at its time limit can leave `.git/index.lock`, and then each
//! later git of the repo fails. zendo removes such a lock only when it knows that its own git made
//! it (answer of the user of 2026-12-08, B4B-201):
//!
//! - the git that zendo ended writes the index (`INDEX_WRITERS`), no lock was there when
//!   it started, and a lock came while it ran: zendo records the state of that lock (its inode,
//!   time and size) right after the kill;
//! - at the next interval, the lock is still the same, no live process has it open, and no live git
//!   runs in the repo (a git of the user that waits for its editor keeps the lock with no open
//!   file). Where the system shows no processes in `/proc` (macOS), zendo cannot be sure, and
//!   the lock stays (B4B-210).
//!
//! Any other lock stays, and the status shows it with the step to delete it by hand when no git
//! runs (NOTESREP-16, NOTESREP-18, `with_step`).
use crate::atomic;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The clock of the times of files runs some milliseconds behind the clock of the process.
const SLACK: Duration = Duration::from_millis(100);

/// The commands of git that take the lock of the index; a `fetch`, a `push` or a `status` of
/// zendo leaves no lock of its own (B4B-201).
const INDEX_WRITERS: [&str; 6] = [
    "add",
    "commit",
    "merge",
    "read-tree",
    "update-index",
    "checkout-index",
];

/// The lock of the index of `repo` and the record of a lock that zendo left, in the git folder:
/// `.git`, or the folder that a `.git` file names (a linked worktree, a git folder apart, B4B-250).
fn lock_of(repo: &Path) -> Option<(PathBuf, PathBuf)> {
    let dot = repo.join(".git");
    let named = || {
        fs::read_to_string(&dot)
            .ok()?
            .lines()
            .find_map(|l| l.strip_prefix("gitdir:"))
            .map(|d| repo.join(d.trim()))
    };
    let git_dir = if dot.is_dir() {
        Some(dot.clone())
    } else {
        named()
    }?;
    git_dir.is_dir().then(|| {
        (
            git_dir.join("index.lock"),
            git_dir.join("zendo/killed-lock"),
        )
    })
}

/// The state of a lock file: its inode, its time in nanoseconds and its size.
fn state(lock: &Path) -> Option<String> {
    let meta = fs::symlink_metadata(lock).ok()?;
    Some(format!(
        "{} {}.{} {}",
        meta.ino(),
        meta.mtime(),
        meta.mtime_nsec(),
        meta.len()
    ))
}

/// The start of a git of zendo: whether it takes the lock of the index, which no lock holds now.
pub(super) fn may_leave_lock(repo: &Path, command: &str) -> bool {
    INDEX_WRITERS.contains(&command)
        && lock_of(repo).is_some_and(|(lock, _)| fs::symlink_metadata(lock).is_err())
}

/// zendo ended its git `pid` of `repo`, which started at `started` with no lock of the index and
/// takes that lock (`may_leave_lock`): a lock that came while it ran is its lock, and its state is
/// recorded.
pub(super) fn killed(repo: &Path, pid: u32, started: SystemTime) {
    let Some((lock, record)) = lock_of(repo) else {
        return;
    };
    let came = fs::symlink_metadata(&lock)
        .and_then(|m| m.modified())
        .is_ok_and(|t| t + SLACK >= started);
    if let (true, Some(state)) = (came, state(&lock)) {
        let _ = fs::create_dir_all(record.parent().unwrap_or(Path::new(".")));
        let _ = atomic::write(&record, format!("{pid} {state}\n"));
    }
}

/// The lock that a git that zendo ended left goes, when it is still the same and no live process
/// uses it; the record goes with it, or when the lock changed. While a process may use the lock,
/// both stay for the next interval.
pub(super) fn clear_killed(repo: &Path) -> Result<(), String> {
    clear_killed_in(repo, Path::new("/proc"))
}

/// As `clear_killed`, with the processes of the system in the folder `proc`.
pub(super) fn clear_killed_in(repo: &Path, proc: &Path) -> Result<(), String> {
    let Some((lock, record)) = lock_of(repo) else {
        return Ok(());
    };
    let Ok(text) = fs::read_to_string(&record) else {
        return Ok(());
    };
    let recorded = text
        .trim()
        .split_once(' ')
        .map(|(_, state)| state.to_string());
    let same = recorded.is_some() && recorded == state(&lock);
    if same && !free(proc, repo, &lock) {
        return Ok(());
    }
    if same {
        fs::remove_file(&lock).map_err(|e| format!("{}: {e}", lock.display()))?;
    }
    fs::remove_file(&record).map_err(|e| format!("{}: {e}", record.display()))
}

/// No live process has `lock` open, and no live git runs in `repo`, as the folder `proc` of the
/// processes shows; false when the system has no such folder.
fn free(proc: &Path, repo: &Path, lock: &Path) -> bool {
    let Ok(processes) = fs::read_dir(proc) else {
        return false;
    };
    let (repo, lock) = (
        repo.canonicalize().unwrap_or(repo.to_path_buf()),
        lock.canonicalize().unwrap_or(lock.to_path_buf()),
    );
    let numbered = processes.flatten().map(|e| e.path()).filter(|p| {
        p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit()))
    });
    let busy = |process: &PathBuf| {
        let opened = fs::read_dir(process.join("fd"))
            .into_iter()
            .flatten()
            .flatten()
            .any(|fd| fs::read_link(fd.path()).is_ok_and(|to| to == lock));
        let git = fs::read_to_string(process.join("comm")).is_ok_and(|c| c.trim() == "git")
            && fs::read_link(process.join("cwd")).is_ok_and(|cwd| cwd.starts_with(&repo));
        opened || git
    };
    !numbered.collect::<Vec<_>>().iter().any(busy)
}

/// The failure `error` of a git of `repo` with the step for the user when it names the lock of the
/// index of the repo by its path, and the lock is there: zendo deletes only a lock that it is sure
/// its own git left, so the user deletes any other by hand when no git runs (NOTESREP-16, FAIL-6,
/// B4B-210). The lock of another index, as an index of zendo's own in `.git/zendo`, has another
/// path and gets no step (B4B-230); a lock that is gone gets none (B4B-241).
pub(super) fn with_step(repo: &Path, error: String) -> String {
    // The path, which git does not translate, and not the words of git, which it does (B4B-240).
    let Some((lock, _)) = lock_of(repo) else {
        return error;
    };
    let Ok(real) = lock.canonicalize() else {
        return error;
    };
    match [&lock, &real]
        .iter()
        .any(|p| error.contains(&*p.to_string_lossy()))
    {
        true => format!(
            "{error} If it stays when no git runs in {}, delete {} by hand.",
            repo.display(),
            real.display()
        ),
        false => error,
    }
}
