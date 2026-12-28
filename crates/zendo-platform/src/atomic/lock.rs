//! The advisory lock of zendo on a file of the user (WRITE-17). The lock is a lock file of zendo,
//! not the file itself: no file of zendo goes into the folder of the user (FAIL-3), the lock
//! holds for a file that another program replaced by a rename, and it is open for reading and
//! writing, which `flock` needs on NFS. The lock files are in a folder that the caller names:
//! `user_locks` for the program, a folder of its own for each test. A lock file stays, so that a
//! reader can tell a file that zendo never wrote from a file that zendo writes now.
use std::fs::{self, File, OpenOptions, TryLockError};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{env, io, thread};

use super::in_place::{Locked, backup_of};
use super::target;
#[cfg(test)]
use zendo_test_support::testing::waits;

/// The lock of a file waits this many times this long for a second zendo (WRITE-17).
const LOCK_TRIES: u32 = 50;
const LOCK_PAUSE: Duration = Duration::from_millis(20);

/// The folder of the lock files of the program: `~/.zendo/locks`, in the folder of the config of
/// the user (`setup::config::config_dir`), one for each zendo of the user, so that two zendo of two
/// repositories that write one file wait for each other.
pub fn user_locks() -> PathBuf {
    let home = env::var_os("HOME").map_or_else(|| PathBuf::from("."), PathBuf::from);
    home.join(".zendo").join("locks")
}

/// The lock file of `path` in `locks`, and the path of the file that a write changes, with its
/// links resolved: the lock file is named by the hash of that path, so that a link and its target
/// have one lock, and the backup is beside it, so that they have one backup (S71-17).
fn lock_file(locks: &Path, path: &Path) -> (PathBuf, PathBuf) {
    use sha2::Digest;
    let real = real_of(path);
    (
        locks.join(format!(
            "{:x}.lock",
            sha2::Sha256::digest(real.as_os_str().as_bytes())
        )),
        real,
    )
}

/// The path of the file that a write of `path` changes, with its links resolved.
fn real_of(path: &Path) -> PathBuf {
    let file = target(path);
    let in_folder = || {
        Some(
            fs::canonicalize(file.parent()?)
                .ok()?
                .join(file.file_name()?),
        )
    };
    fs::canonicalize(&file)
        .ok()
        .or_else(in_folder)
        .unwrap_or(file)
}

/// Takes the lock of `path`, a lock file in the folder `locks`. A second zendo that holds it
/// longer than a second gives an error, not a wait without end.
/// A lock folder that does not work stops the write: with no lock, a write of a second zendo
/// could meet this one halfway (FAIL-1). The message names the folder (FAIL-6, S71-18).
pub fn lock(locks: &Path, path: &Path) -> io::Result<Locked> {
    lock_tries(locks, path, LOCK_TRIES)
}

/// The lock of `path` when no zendo holds it now; none when one does: its write runs, and its
/// backup is no backup that waits (WRITE-23).
pub fn try_lock(locks: &Path, path: &Path) -> io::Result<Option<Locked>> {
    match lock_tries(locks, path, 1) {
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(None),
        locked => locked.map(Some),
    }
}

/// The backup `name~~` of the file `path`: beside the file that a link names (W72-5).
pub fn backup_for(path: &Path) -> PathBuf {
    backup_of(&real_of(path))
}

/// The backup of `path` in the form of `path`, for a message (FAIL-6): when it is beside `path`,
/// also in a folder that `path` reaches through a link, it is the name of the backup in the
/// folder of `path`; else it is the backup with its canonical folder.
pub fn backup_shown(path: &Path) -> PathBuf {
    let backup = backup_for(path);
    match backup.file_name() {
        Some(name) if beside(path, &backup) => path.with_file_name(name),
        _ => backup,
    }
}

/// Whether `backup`, a canonical path, is in the folder of `path`, also a folder that `path`
/// reaches through a link.
fn beside(path: &Path, backup: &Path) -> bool {
    let folder = path.parent().map(|p| {
        if p.as_os_str().is_empty() {
            Path::new(".")
        } else {
            p
        }
    });
    folder.and_then(|p| fs::canonicalize(p).ok()).as_deref() == backup.parent()
}

/// Whether the name `backup`, a `name~~`, holds a backup of zendo (WRITE-26, WRITE-40): the name is
/// there, and it is no link to no file, also through a file. A link that zendo cannot follow, as a
/// link to itself, counts as a backup, so that nothing goes past a backup that zendo cannot read. A
/// look at the name that fails says nothing of a backup: only the check of a read and of a write,
/// `no_backup`, gives the error of the look; the other places say none, and the step after them
/// gives the error of the system (FAIL-6). Each place that asks whether a backup waits reads it so.
pub fn holds_backup(backup: &Path) -> bool {
    fs::symlink_metadata(backup).is_ok() && !super::in_place::to_no_file(backup)
}

/// The refusal of a change of the file `path` while its backup `name~~` waits (WRITE-26): a move, a
/// delete or a new file; none when no backup is there. The message names the backup with its folder
/// when it is not beside `path` (FAIL-6, S73-1). A `name~~` that links to nothing is no backup, as
/// the look of the backups reads it; a link that zendo cannot follow waits. A look at `name~~` that
/// fails refuses no move, delete or new file; each write still fails with the error of the system,
/// in `no_backup` or, for `keep_beside`, at its temp file or its link.
pub fn backup_waits(path: &Path) -> Option<io::Error> {
    let backup = backup_for(path);
    if !holds_backup(&backup) {
        return None;
    }
    let shown = if beside(path, &backup) {
        super::name(&backup)
    } else {
        backup.display().to_string()
    };
    Some(super::in_place::waits(&shown))
}

/// The shared lock of zendo on a file of the user: while it is held, no write of zendo changes
/// the file, and the reads of zendo go on (WRITE-17). The sync of the notes holds it while it
/// copies the file into its stage, which git reads in place of the file (B4B-1).
pub struct Held {
    _lock: File,
}

/// The end of a hold lets the lock go for every copy of the open lock file, also for the copy
/// that a program that zendo starts holds from its fork to its exec (WRITE-17).
impl Drop for Held {
    fn drop(&mut self) {
        let _ = self._lock.unlock();
    }
}

/// The shared lock of `path` in `locks`; none when a write of zendo holds the lock of the file
/// longer than the tries of the lock. A lock folder that does not work is an error (FAIL-1).
pub fn hold(locks: &Path, path: &Path) -> io::Result<Option<Held>> {
    let name = lock_file(locks, path).0;
    match take_named(locks, &name, File::try_lock_shared, LOCK_TRIES) {
        Ok(file) => Ok(Some(Held { _lock: file })),
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(None),
        Err(error) => Err(error),
    }
}

/// The lock file `name` in `locks`, taken with `try_lock`. A check removes a lock file that it made
/// (`check_locked`), also while another zendo waits on it: that zendo then holds the lock of a
/// file with no name, and takes the lock again on the file that the name names now, so that a
/// second writer waits and a reader sees the lock file (WRITE-17).
fn take_named(
    locks: &Path,
    name: &Path,
    try_lock: impl Fn(&File) -> Result<(), TryLockError> + Copy,
    tries: u32,
) -> io::Result<File> {
    for _ in 0..LOCK_TRIES {
        let file = open_lock(locks, name)?;
        take(&file, try_lock, tries)?;
        if names(name, &file) {
            return Ok(file);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::WouldBlock,
        "the lock file of zendo kept going away",
    ))
}

/// The name `name` names the open file `file`: the same file of the same disk.
fn names(name: &Path, file: &File) -> bool {
    match (fs::metadata(name), file.metadata()) {
        (Ok(named), Ok(open)) => named.dev() == open.dev() && named.ino() == open.ino(),
        _ => false,
    }
}

/// The lock file `name` in the folder `locks`, made when it is not there. The message of a folder
/// that does not work names it (FAIL-6, S71-18).
fn open_lock(locks: &Path, name: &Path) -> io::Result<File> {
    let folder = |error: io::Error| open_failed(locks, error);
    fs::create_dir_all(locks).map_err(folder)?;
    // Read and write: on NFS an exclusive `flock` needs a file open for writing (flock(2)).
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(name)
        .map_err(folder)
}

fn lock_tries(locks: &Path, path: &Path, tries: u32) -> io::Result<Locked> {
    // FAIL-9: no write starts while zendo ends by a panic, and each write takes this lock.
    super::stop::alive()?;
    let (name, real) = lock_file(locks, path);
    let file = take_named(locks, &name, File::try_lock, tries)?;
    let near = path.parent().and_then(|p| {
        fs::canonicalize(if p.as_os_str().is_empty() {
            Path::new(".")
        } else {
            p
        })
        .ok()
    });
    Ok(Locked::new(
        target(path),
        backup_of(&real),
        near.as_deref() != real.parent(),
        file,
    ))
}

/// The bytes of the file `path`, read under the shared lock of zendo in `locks`, so that a read
/// of zendo never sees a write of zendo halfway. A file with no lock file was never written by
/// zendo: it is read as it is, and again under the lock if a lock file came during the read.
/// After the tries of the lock the file is read as another program reads it (FAIL-1), unless a
/// write of zendo is halfway (S71-20).
pub fn read(locks: &Path, path: &Path) -> io::Result<Vec<u8>> {
    read_with(locks, path, &|_| (), u64::MAX)
}

/// As `read`, with `tries` tries of the shared lock, and whether a second zendo still held the
/// lock after them: a reader that must not wait long tries the lock fewer times (A3R-20).
pub fn read_within(locks: &Path, path: &Path, tries: u32) -> (io::Result<Vec<u8>>, bool) {
    read_within_up_to(locks, path, tries, u64::MAX)
}

/// As `read_within`, with at most `most` bytes: a file that gives more is not read to its end, and
/// the read fails with `FileTooLarge`, whatever its size says (FAIL-1).
pub fn read_within_up_to(
    locks: &Path,
    path: &Path,
    tries: u32,
    most: u64,
) -> (io::Result<Vec<u8>>, bool) {
    let (name, real) = lock_file(locks, path);
    // A lock file that a check removed while this read waited on it is no lock any more: the read
    // takes the lock of the file of the name again (`take_named`).
    for _ in 0..LOCK_TRIES {
        let Ok(shared) = File::open(&name) else {
            return (read_with(locks, path, &|_| (), most), false);
        };
        match take(&shared, File::try_lock_shared, tries.max(1)) {
            Ok(()) if names(&name, &shared) => return (read_held(shared, path, most), false),
            Ok(()) => {}
            Err(error) => {
                let held = error.kind() == io::ErrorKind::WouldBlock;
                return (unlocked_read(path, &backup_of(&real), &|_| (), most), held);
            }
        }
    }
    (unlocked_read(path, &backup_of(&real), &|_| (), most), false)
}

/// The place in a read where a test does what a second writer does (S71-26): after the read of
/// a file with no lock file, and after the first read without the lock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum ReadStep {
    NoLockFile,
    Unlocked,
}

/// As `read`, with at most `most` bytes; a test runs `between` at each `ReadStep`.
pub(super) fn read_with(
    locks: &Path,
    path: &Path,
    between: &dyn Fn(ReadStep),
    most: u64,
) -> io::Result<Vec<u8>> {
    let (name, real) = lock_file(locks, path);
    let open = || File::open(&name).ok();
    // A lock file that a check removed while this read waited on it is no lock any more: the read
    // goes on with the file of the name, or with no lock file when the name is gone.
    for _ in 0..LOCK_TRIES {
        let shared = match open() {
            Some(file) => file,
            None => {
                let bytes = read_up_to(path, most);
                between(ReadStep::NoLockFile);
                match open() {
                    None => return bytes,
                    Some(file) => file,
                }
            }
        };
        match take(&shared, File::try_lock_shared, LOCK_TRIES) {
            Ok(()) if names(&name, &shared) => return read_held(shared, path, most),
            Ok(()) => {}
            Err(_) => return unlocked_read(path, &backup_of(&real), between, most),
        }
    }
    unlocked_read(path, &backup_of(&real), between, most)
}

/// The bytes of `path`, read under the shared lock that `shared` holds; the end of the read lets
/// the lock go for every copy of the open lock file, as the end of a hold does (WRITE-17).
fn read_held(shared: File, path: &Path, most: u64) -> io::Result<Vec<u8>> {
    let _held = Held { _lock: shared };
    read_up_to(path, most)
}

/// Takes a lock of `file` with `try_lock`, with `tries` tries (WRITE-17).
fn take(
    file: &File,
    try_lock: impl Fn(&File) -> Result<(), TryLockError>,
    tries: u32,
) -> io::Result<()> {
    for n in 1..=tries {
        match try_lock(file) {
            Ok(()) => return Ok(()),
            // A pause between two tries, none after the last one (S74-11).
            Err(TryLockError::WouldBlock) if n < tries => pause(),
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::WouldBlock,
        "a second zendo holds its lock",
    ))
}

/// The pause between two tries of a lock. In a test, also of the root through the feature
/// `testing`, the hooks of the pauses can take its place (`pause_hooks`); in a test of the
/// platform, a pause can be a step of the test (`testing::waits::on_pause`).
fn pause() {
    #[cfg(any(test, feature = "testing"))]
    if super::pause_hooks::paused() {
        return;
    }
    #[cfg(test)]
    if waits::paused_by_test() {
        return;
    }
    thread::sleep(LOCK_PAUSE);
}

#[path = "lock_read.rs"]
mod bytes;
#[path = "lock_check.rs"]
mod check;
#[cfg(test)]
use bytes::up_to;
use bytes::{read_up_to, unlocked_read};
#[cfg(test)]
use check::EMFILE;
pub use check::check_locked;
use check::open_failed;

#[cfg(test)]
#[path = "lock_tests.rs"]
mod tests;
