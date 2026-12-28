//! The message board between zendo sessions (BOARD, ADR 0021): a journal of the user that the MCP
//! servers, the watches and the zendo processes append to, and the state that it folds into.

mod beats;
mod deliver;
mod journal;
pub mod schema;
pub mod tools;
mod tools_posts;
pub mod watch;

pub use beats::Beat;
pub use journal::COMPACT_BYTES;
pub use journal::{Journal, Place};
pub use tools_posts::post_json;

use crate::procs;
use rustix::process::{Pid, test_kill_process};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs, io, process as std_process};

/// The time now, in milliseconds since the Unix epoch.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// A new id with the prefix `p`: the time and the process, so two writers never collide.
pub fn new_id(p: &str) -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    format!(
        "{p}{:x}{:x}{:x}",
        now_ms(),
        std_process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    )
}

/// The folder of the board of the user: `$ZENDO_BOARD_DIR`, else `~/.zendo/board`. None without
/// a full path: the board would be in the current folder (TRUST-11).
pub fn default_dir() -> Option<PathBuf> {
    dir_of(env::var_os("ZENDO_BOARD_DIR"), env::var_os("HOME"))
}

/// The folder of the board for the values `board` of `ZENDO_BOARD_DIR` and `home` of `HOME`.
fn dir_of(board: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    let set = |v: Option<OsString>| v.filter(|v| !v.is_empty()).map(PathBuf::from);
    let dir = set(board).or_else(|| set(home).map(|h| h.join(".zendo").join("board")))?;
    dir.is_absolute().then_some(dir)
}

/// The name of a repository on the board: the path of its main checkout, so its worktrees share
/// it (ADR 0021). `dir` is any folder in the repository or in one of its worktrees.
pub fn repo_of(dir: &Path) -> String {
    let out = std_process::Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(dir)
        .output();
    let common = out
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    let main = common
        .map(PathBuf::from)
        .and_then(|c| c.parent().map(Path::to_path_buf));
    let path = main.unwrap_or_else(|| dir.to_path_buf());
    fs::canonicalize(&path)
        .unwrap_or(path)
        .display()
        .to_string()
}

/// The start time of the process `pid`, so that another process with the same id does not count
/// (BOARD-30): from `/proc` on Linux and from libproc on macOS. None where zendo cannot read it.
pub fn proc_start(pid: u32) -> Option<u64> {
    procs::start(pid)
}

/// The error number of a signal to a process of another user, on Linux and on macOS.
const EPERM: i32 = 1;

/// Whether a process of the number `pid` is there, by the signal 0, which reaches no process: it
/// is, it is not, or none: a process of another user is there, whom zendo may not signal.
pub fn proc_there(pid: u32) -> Option<bool> {
    let Some(p) = i32::try_from(pid).ok().and_then(Pid::from_raw) else {
        return Some(false);
    };
    match test_kill_process(p).map_err(io::Error::from) {
        Ok(()) => Some(true),
        Err(error) if error.raw_os_error() == Some(EPERM) => None,
        Err(_) => Some(false),
    }
}

/// Whether a zendo of the number `pid` runs that may have moved a folder aside for its delete at
/// `aside`, the change time of that folder (FILES-151): see `owns`.
pub fn zendo_runs(pid: u32, aside: Option<SystemTime>) -> bool {
    owns(proc_there(pid), || Owner {
        name: procs::name(pid),
        own: procs::name(std_process::id()),
        started: procs::started(pid),
        aside,
    })
}

/// How much later than the change time of its folder a process may have started and still own it:
/// the start and the change time come from the wall clock, which can step between them.
const OWNER_MARGIN: Duration = Duration::from_secs(5);

/// What zendo reads of the process of a folder of a delete: the name of its program, the name of
/// the program of this zendo, when it started, and the change time of the folder.
struct Owner {
    name: Option<String>,
    own: Option<String>,
    started: Option<SystemTime>,
    aside: Option<SystemTime>,
}

/// A process that may still delete its folder: there, of a program named zendo or of the name of
/// this program (a renamed zendo), and started before the folder went aside, within
/// `OWNER_MARGIN`; also a process of another user (`there` none), whom zendo may not signal, and a
/// process whose name or start zendo cannot read. A program, also a later zendo, that took the
/// number after the crash does not count, unless it started within `OWNER_MARGIN` of the move
/// aside: then the folder stays aside until a later start, and no file is lost.
fn owns(there: Option<bool>, owner: impl FnOnce() -> Owner) -> bool {
    let Some(there) = there else {
        return true;
    };
    let owner = there.then(owner);
    owner.is_some_and(|o| {
        let zendo = o
            .name
            .as_ref()
            .is_none_or(|n| n.contains("zendo") || o.own.as_ref() == Some(n));
        let before = o.started.zip(o.aside).is_none_or(|(started, aside)| {
            aside
                .checked_add(OWNER_MARGIN)
                .is_none_or(|limit| started <= limit)
        });
        zendo && before
    })
}

/// The process `pid` runs, and started at `start` when that is known.
pub fn proc_alive(pid: u32, start: Option<u64>) -> bool {
    let Some(p) = Pid::from_raw(pid as i32) else {
        return false;
    };
    let alive = test_kill_process(p).is_ok();
    alive && (start.is_none() || proc_start(pid) == start)
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "state_tests.rs"]
mod state_tests;

#[cfg(test)]
#[path = "compact_tests.rs"]
mod compact_tests;
