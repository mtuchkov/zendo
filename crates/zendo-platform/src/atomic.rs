//! The writes of user data (FAIL-2). `write` is complete or does not happen: the new content goes
//! to a temporary file beside the file, and a rename puts it in place; a link stays a link, and
//! the file keeps its permissions. `lock` and `Locked::write` are the write of the runtime: in
//! place, with a backup, under a lock (ADR 0029, WRITE-5, WRITE-8, WRITE-17); `read` is the read of
//! zendo under that lock.
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};

mod backup;
mod in_place;
mod lock;
#[cfg(any(test, feature = "testing"))]
mod pause_hooks;
mod stop;
mod update;

pub use in_place::backup_of;
pub use in_place::{Locked, in_place, is_backup};
pub use in_place::{Step, disk};
pub use lock::{
    Held, backup_for, backup_shown, backup_waits, check_locked, hold, holds_backup, lock, read,
    read_within, read_within_up_to, try_lock, user_locks,
};
#[cfg(any(test, feature = "testing"))]
pub use pause_hooks::{on_first_pause, pause_by, pauses};
pub use stop::{alive, stopped};
#[cfg(any(test, feature = "testing"))]
pub use update::meet_halfway;
pub use update::update;

/// No write starts from now on (FAIL-9). Only the hook of a panic calls it: the process ends then.
pub fn stop() {
    stop::stop();
}

/// Write `contents` to `path`: the whole content, or nothing.
pub fn write(path: &Path, contents: impl AsRef<[u8]>) -> io::Result<()> {
    write_with(path, |f| f.write_all(contents.as_ref()))
}

/// Write to `path` what `fill` writes. When `fill` or a later step fails, `path` keeps the content
/// that it had, and the temporary file goes.
pub fn write_with(path: &Path, fill: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    write_at(&target(path), fill)
}

/// Write `contents` to `path` as a new file in its place, whole or not at all: a link at `path`
/// becomes a file; the file that it names does not change.
pub fn replace(path: &Path, contents: impl AsRef<[u8]>) -> io::Result<()> {
    write_at(path, |f| f.write_all(contents.as_ref()))
}

fn write_at(target: &Path, fill: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    write_when(stop::alive(), target, fill)
}

/// The write of `write_at`, when zendo is `alive`: else its error, and no file (FAIL-9).
fn write_when(
    alive: io::Result<()>,
    target: &Path,
    fill: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    alive?;
    let tmp = temp_beside(target);
    let done = put(target, &tmp, fill);
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    done
}

fn put(
    target: &Path,
    tmp: &Path,
    fill: impl FnOnce(&mut File) -> io::Result<()>,
) -> io::Result<()> {
    let mut f = OpenOptions::new().write(true).create_new(true).open(tmp)?;
    if let Ok(meta) = fs::metadata(target) {
        f.set_permissions(meta.permissions())?;
    }
    fill(&mut f)?;
    f.sync_all()?;
    drop(f);
    fs::rename(tmp, target)
}

/// The file that gets the content: for a link, the file that the link names, also when it does not
/// exist yet; else `path`.
pub(crate) fn target(path: &Path) -> PathBuf {
    let Ok(link) = fs::read_link(path) else {
        return path.to_path_buf();
    };
    let named = if link.is_absolute() {
        link
    } else {
        path.parent().unwrap_or(Path::new("")).join(link)
    };
    fs::canonicalize(&named).unwrap_or(named)
}

/// A new hidden name in the folder of `target`: the tree and the file list skip it.
fn temp_beside(target: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = target
        .file_name()
        .map_or_else(Default::default, |n| n.to_string_lossy().into_owned());
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    target.with_file_name(format!(".{name}.zendo-{}-{n}.tmp", process::id()))
}

/// Whether `error` of a look at a path says that it names no file: none is there, or the path goes
/// through a file (WRITE-40).
fn no_file(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

/// A file that is not there is an answer, not a failure.
fn found<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// The name of a file for a message: the user knows the folder (FAIL-6).
fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
#[path = "atomic_tests.rs"]
mod tests;
