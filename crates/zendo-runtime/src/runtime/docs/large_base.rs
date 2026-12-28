//! The copies of the bases of the large documents (ADR 0053; DOC-37, DOC-40, DOC-41, DOC-42). A
//! copy is a file of zendo in the folder `bases` beside the folder of the locks: `~/.zendo/bases`
//! in the program, a folder of its own in each test; never a folder of the user. Its name is the
//! process and the key that the core gives, so two zendo never share one. A copy is written with
//! the write of user data (`Locked::write`, ADR 0029) as a new file, with no backup, and is whole
//! or not there; a save reads it only while it has the block sums of the base of its draft.
//!
//! Each zendo marks the folder with the name of its process and holds the shared lock of that name
//! from its start. At its start, zendo removes the mark and the copies of each process whose lock
//! nobody holds, the copies that a crash left, with their lock files (DOC-41).
use std::collections::BTreeSet;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::{fs, io, process};

use super::large_save::is_base;
use crate::atomic;
use crate::atomic::{Held, Step};
use crate::core::shared::large_draft::{Base, Copy};

/// The folder of the copies beside the folder of the locks `locks`.
pub fn folder(locks: &Path) -> PathBuf {
    locks.parent().unwrap_or(Path::new(".")).join("bases")
}

/// The file of the copy `key` of this process.
fn name(locks: &Path, key: u64) -> PathBuf {
    folder(locks).join(format!("{}-{key}", process::id()))
}

/// Copies the file `path` into the copy `key`, when it has the bytes of `base`; false when it has
/// other bytes, and nothing is written (DOC-37).
pub fn keep(locks: &Path, path: &Path, base: &Base, key: u64) -> io::Result<bool> {
    keep_with(locks, path, base, key, &atomic::disk)
}

/// As `keep`, with the steps of the write on `disk`: a test stops the write halfway (DOC-40).
pub(in crate::runtime) fn keep_with(
    locks: &Path,
    path: &Path,
    base: &Base,
    key: u64,
    disk: &dyn Fn(Step) -> io::Result<()>,
) -> io::Result<bool> {
    let bytes = atomic::read(locks, path)?;
    if !is_base(base, &bytes) {
        return Ok(false);
    }
    put(locks, key, &bytes, disk).map(|()| true)
}

/// The bytes `bytes` in the copy `key`, a new file in the folder of the copies, which only its
/// user opens. A write that does not end leaves no part of the copy (DOC-40, FAIL-2).
fn put(
    locks: &Path,
    key: u64,
    bytes: &[u8],
    disk: &dyn Fn(Step) -> io::Result<()>,
) -> io::Result<()> {
    let folder = folder(locks);
    fs::create_dir_all(&folder)?;
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o700))?;
    forget(locks, key)?;
    let copy = name(locks, key);
    atomic::lock(locks, &copy)?
        .write_with(None, bytes, disk)
        .inspect_err(|_| drop(fs::remove_file(&copy)))
}

/// The bytes of the copy `key`, while they are the bytes of `base`; none for a copy that is not
/// there, is not whole, or holds another base.
pub fn read(locks: &Path, key: u64, base: &Base) -> Option<Vec<u8>> {
    fs::read(name(locks, key))
        .ok()
        .filter(|bytes| is_base(base, bytes))
}

/// The bytes that a save wrote go into the copy `next`; the core removes the copy `held` when the
/// draft does not need it any more.
pub fn renew(locks: &Path, copy: Copy, bytes: &[u8]) -> io::Result<()> {
    put(locks, copy.next, bytes, &atomic::disk)
}

/// Removes the copy `key` and its lock file; a copy that is not there is no failure.
pub fn forget(locks: &Path, key: u64) -> io::Result<()> {
    remove(locks, &name(locks, key))
}

/// The start of zendo: this zendo holds the lock of its process, with its mark in the folder, and
/// then the copies that a crash left go; a copy that cannot go is told, and the next start tries
/// again (DOC-41).
pub fn start(locks: &Path) -> (Option<Held>, io::Result<()>) {
    let mark = folder(locks).join(process::id().to_string());
    let marked = fs::create_dir_all(folder(locks))
        .and_then(|()| atomic::lock(locks, &mark)?.write(None, b""));
    let held = atomic::hold(locks, &mark).ok().flatten();
    (held, marked.and(clean(locks)))
}

/// Removes the mark and the copies of each process whose lock no running zendo holds, with their
/// lock files (DOC-41); the first failure is told after the others went.
pub fn clean(locks: &Path) -> io::Result<()> {
    let folder = folder(locks);
    let names: Vec<String> = match fs::read_dir(&folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        read => read?
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect(),
    };
    let processes: BTreeSet<&str> = names
        .iter()
        .map(|name| {
            name.split_once('-')
                .map_or(name.as_str(), |(process, _)| process)
        })
        .collect();
    processes
        .into_iter()
        .map(|process| clean_process(locks, &folder, process, &names))
        .fold(Ok(()), io::Result::and)
}

/// The copies of `process` among `names` go, and then its mark, when no running zendo holds its
/// lock.
fn clean_process(locks: &Path, folder: &Path, process: &str, names: &[String]) -> io::Result<()> {
    let mark = folder.join(process);
    let Some(free) = atomic::try_lock(locks, &mark)? else {
        return Ok(());
    };
    let copies = format!("{process}-");
    let gone = names
        .iter()
        .filter(|name| name.starts_with(&copies))
        .map(|name| remove(locks, &folder.join(name)))
        .fold(Ok(()), io::Result::and);
    let marked = remove(locks, &mark);
    drop(free);
    gone.and(marked)
}

/// Removes the file `path` of zendo and its lock file.
fn remove(locks: &Path, path: &Path) -> io::Result<()> {
    let removed = forget_file(path);
    removed.and(atomic::remove_lock(locks, path))
}

fn forget_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        done => done,
    }
}

#[cfg(test)]
#[path = "large_base_tests.rs"]
mod tests;
