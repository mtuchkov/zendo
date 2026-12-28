//! The check of a file under the lock of zendo that leaves no lock file of its own, and the words
//! of a lock folder that does not work (WRITE-17, FAIL-6).
use super::{Path, fs, io, lock, lock_file};

/// `check` of the file `path` under the lock of zendo (WRITE-17), with one open lock file at a
/// time. A lock file that the check made goes again at its end: a check is no write of zendo, so a
/// file that zendo never wrote keeps no lock file in `locks`.
pub fn check_locked<T>(locks: &Path, path: &Path, check: impl FnOnce() -> T) -> io::Result<T> {
    let (name, _) = lock_file(locks, path);
    let had = fs::symlink_metadata(&name).is_ok();
    let held = lock(locks, path)?;
    let seen = check();
    // The name goes while the lock holds, so that a zendo that waits on it finds its name gone
    // when it gets the lock, and takes the lock again (`take_named`).
    if !had {
        let _ = fs::remove_file(&name);
    }
    drop(held);
    Ok(seen)
}

/// The error number of a process that has as many open files as the system lets it have, on
/// Linux and on macOS.
pub(super) const EMFILE: i32 = 24;

/// The error of the lock folder `locks` from `error`: it names the folder, or the limit of open
/// files of the process when that is the cause (FAIL-6, S71-18).
pub(super) fn open_failed(locks: &Path, error: io::Error) -> io::Error {
    let why = match error.raw_os_error() {
        Some(EMFILE) => format!(
            "zendo has too many files open ({error}): close files or programs, or raise the limit \
             of open files of the system"
        ),
        _ => format!(
            "the lock folder {} does not work ({error}): make it a folder that zendo can write",
            locks.display()
        ),
    };
    io::Error::new(error.kind(), why)
}
