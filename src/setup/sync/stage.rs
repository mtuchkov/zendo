//! The commit of the sync: the changed files of a folder, each under the lock of zendo while git
//! reads it (WRITE-17).
use super::*;
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;

/// A changed file of the status, by its path in the repo.
struct Change {
    path: OsString,
    /// Not in the index: a new file, which can go before the add.
    untracked: bool,
}

/// Commit the changes inside `dir`, under the locks of zendo of the user (`atomic::user_locks`).
pub fn commit(repo: &Path, dir: &Path, message: &str) -> Result<bool, String> {
    commit_in(repo, dir, message, &crate::atomic::user_locks())
}

/// Commit the changes inside `dir`, with the lock files of zendo in `locks`. Returns true when it
/// made a commit. Each changed file is under the shared lock of zendo from the add to the end of
/// the commit, and git reads only those files: no write in place of zendo truncates a note while
/// git reads it, so no commit takes a note that a write holds halfway, and no git dies on it with
/// `.git/index.lock` left behind (WRITE-17, NOTESREP-2, NOTESREP-16). A note that a write holds
/// longer than the tries of the lock waits for the next commit. A backup `name~~` of zendo, of a
/// write that runs or of one that did not end, goes into no commit (WRITE-24, FAIL-7, S73-3): a
/// backup that an earlier commit has stays tracked with its change not staged, which the
/// autostash of the pull keeps (S73-10).
pub fn commit_in(repo: &Path, dir: &Path, message: &str, locks: &Path) -> Result<bool, String> {
    let t = Duration::from_secs(10);
    let held = changed(repo, dir, t)?.into_iter().filter_map(|change| hold(repo, locks, change).transpose()).collect::<std::io::Result<Vec<_>>>().map_err(|e| e.to_string())?;
    if held.is_empty() {
        return Ok(false);
    }
    // Literal names: a note named `a*.md` is that note, not a pattern of other notes.
    let paths: Vec<&OsStr> = held.iter().map(|(_, path)| path.as_os_str()).collect();
    run(repo, &with(&["--literal-pathspecs", "add", "-A", "--"], &paths), t)?;
    if run(repo, &with(&["--literal-pathspecs", "diff", "--cached", "--quiet", "--"], &paths), t).is_ok() {
        return Ok(false);
    }
    run(repo, &with(&["--literal-pathspecs", "commit", "-q", "-m", message, "--"], &paths), t)?;
    Ok(true)
}

/// The arguments `args` of git, then the paths.
fn with<'a>(args: &[&'a str], paths: &[&'a OsStr]) -> Vec<&'a OsStr> {
    args.iter().map(|a| OsStr::new(*a)).chain(paths.iter().copied()).collect()
}

/// The changed files inside `dir` but the backups of zendo, each by itself, also in a new folder.
/// The status writes no index: a git that a write meets halfway leaves no `.git/index.lock`.
fn changed(repo: &Path, dir: &Path, t: Duration) -> Result<Vec<Change>, String> {
    let rel = dir.strip_prefix(repo).unwrap_or(dir).as_os_str();
    let rel = if rel.is_empty() { OsStr::new(".") } else { rel };
    let args = ["--no-optional-locks", "--literal-pathspecs", "status", "--porcelain", "-z", "--no-renames", "--untracked-files=all", "--"].map(OsStr::new);
    let out = run(repo, &[&args[..], &[rel]].concat(), t)?;
    // Each entry is `XY path`, ended by a zero byte.
    let change = |entry: &[u8]| Change { path: OsStr::from_bytes(&entry[3..]).to_owned(), untracked: entry.starts_with(b"??") };
    Ok(out.split(|b| *b == 0).filter(|entry| entry.len() > 3).map(change).filter(|c| !crate::atomic::is_backup(Path::new(&c.path))).collect())
}

/// The change with the shared lock of its file; none when a write holds the lock too long, or
/// when a new file went before the lock.
fn hold(repo: &Path, locks: &Path, change: Change) -> std::io::Result<Option<(crate::atomic::Held, OsString)>> {
    let file = repo.join(&change.path);
    let Some(held) = crate::atomic::hold(locks, &file)? else {
        return Ok(None);
    };
    let gone = change.untracked && std::fs::symlink_metadata(&file).is_err();
    Ok((!gone).then_some((held, change.path)))
}
