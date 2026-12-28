//! The copies of the bases of the large documents (ADR 0053; DOC-37, DOC-40, DOC-41, DOC-42). A
//! copy is a file of zendo in the folder `bases` beside the folder of the locks: `~/.zendo/bases`
//! in the program, a folder of its own in each test; never a folder of the user. Its name is the
//! process and the key that the core gives, so two zendo never share one. A copy is written with
//! the write of user data (`Locked::write`, ADR 0029) as a new file, with no backup, and is whole
//! or not there; a save reads it only while it has the block sums of the base of its draft.
//!
//! Each zendo holds the shared lock of the name of its process in the folder from its start. At
//! its start, zendo removes the copies of each process whose lock nobody holds: the copies that a
//! crash left (DOC-41).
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

/// The bytes that a save wrote go into the copy `next`, and then the copy `held` goes.
pub fn renew(locks: &Path, copy: Copy, bytes: &[u8]) -> io::Result<()> {
    put(locks, copy.next, bytes, &atomic::disk)?;
    forget(locks, copy.held)
}

/// Removes the copy `key`; a copy that is not there is no failure.
pub fn forget(locks: &Path, key: u64) -> io::Result<()> {
    forget_file(&name(locks, key))
}

/// The start of zendo: the copies that a crash left go, and this zendo holds the lock of its
/// process while it runs (DOC-41).
pub fn start(locks: &Path) -> io::Result<Option<Held>> {
    clean(locks)?;
    fs::create_dir_all(folder(locks))?;
    atomic::hold(locks, &folder(locks).join(process::id().to_string()))
}

/// Removes the copies of each process whose lock no running zendo holds (DOC-41).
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
        .filter_map(|name| name.split_once('-').map(|(process, _)| process))
        .collect();
    for process in processes {
        let Some(_free) = atomic::try_lock(locks, &folder.join(process))? else {
            continue;
        };
        let mine = format!("{process}-");
        names
            .iter()
            .filter(|name| name.starts_with(&mine))
            .try_for_each(|name| forget_file(&folder.join(name)))?;
    }
    Ok(())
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
