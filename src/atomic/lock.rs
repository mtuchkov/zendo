//! The advisory lock of zendo on a file of the user (WRITE-17). The lock is a lock file of zendo,
//! not the file itself: no file of zendo goes into the folder of the user (FAIL-3), the lock
//! holds for a file that another program replaced by a rename, and it is open for reading and
//! writing, which `flock` needs on NFS. The lock files are in a folder that the caller names:
//! `user_locks` for the program, a folder of its own for each test. A lock file stays, so that a
//! reader can tell a file that zendo never wrote from a file that zendo writes now.
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::in_place::{Locked, backup_of};
use super::target;

/// The lock of a file waits this many times this long for a second zendo (WRITE-17).
const LOCK_TRIES: u32 = 50;
const LOCK_PAUSE: Duration = Duration::from_millis(20);

/// The folder of the lock files of the program: `~/.zendo/locks`, one for each zendo of the
/// user, so that two zendo of two repositories that write one file wait for each other.
pub fn user_locks() -> PathBuf {
    crate::setup::config::config_dir().join("locks")
}

/// The lock file of `path` in `locks`: named by the hash of the path of the file that a write
/// changes, with its links resolved, so that a link and its target have one lock.
fn lock_file(locks: &Path, path: &Path) -> PathBuf {
    use sha2::Digest;
    let file = target(path);
    let in_folder = || Some(fs::canonicalize(file.parent()?).ok()?.join(file.file_name()?));
    let real = fs::canonicalize(&file).ok().or_else(in_folder).unwrap_or(file);
    locks.join(format!("{:x}.lock", sha2::Sha256::digest(real.as_os_str().as_bytes())))
}

/// Takes the lock of `path`, a lock file in the folder `locks`. A second zendo that holds it
/// longer than a second gives an error, not a wait without end.
pub fn lock(locks: &Path, path: &Path) -> io::Result<Locked> {
    let name = lock_file(locks, path);
    fs::create_dir_all(locks)?;
    // Read and write: on NFS an exclusive `flock` needs a file open for writing (flock(2)).
    let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(name)?;
    take(&file, File::try_lock)?;
    Ok(Locked::new(target(path), backup_of(path), file))
}

/// The bytes of the file `path`, read under the shared lock of zendo in `locks`, so that a read
/// of zendo never sees a write of zendo halfway. A file with no lock file was never written by
/// zendo: it is read as it is, and again under the lock if a lock file came during the read.
/// After the tries of the lock the file is read as another program reads it (FAIL-1).
pub fn read(locks: &Path, path: &Path) -> io::Result<Vec<u8>> {
    let name = lock_file(locks, path);
    let open = || File::open(&name).ok();
    let shared = match open() {
        Some(file) => file,
        None => {
            let bytes = fs::read(path);
            match open() {
                None => return bytes,
                Some(file) => file,
            }
        }
    };
    let _ = take(&shared, File::try_lock_shared);
    fs::read(path)
}

/// Takes a lock of `file` with `try_lock`, with the tries of WRITE-17.
fn take(file: &File, try_lock: impl Fn(&File) -> Result<(), TryLockError>) -> io::Result<()> {
    for _ in 0..LOCK_TRIES {
        match try_lock(file) {
            Ok(()) => return Ok(()),
            Err(TryLockError::WouldBlock) => std::thread::sleep(LOCK_PAUSE),
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
    Err(io::Error::new(io::ErrorKind::WouldBlock, "a second zendo holds its lock"))
}

#[cfg(test)]
#[path = "lock_tests.rs"]
mod tests;
