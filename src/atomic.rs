//! The writes of user data (FAIL-2). `write` is complete or does not happen: the new content goes
//! to a temporary file beside the file, and a rename puts it in place; a link stays a link, and
//! the file keeps its permissions. `lock` and `Locked::write` are the write of the runtime: in
//! place, with a backup, under a lock (ADR 0029, WRITE-5, WRITE-8, WRITE-17).
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Write `contents` to `path`: the whole content, or nothing.
pub fn write(path: &Path, contents: impl AsRef<[u8]>) -> io::Result<()> {
    write_with(path, |f| f.write_all(contents.as_ref()))
}

/// Write to `path` what `fill` writes. When `fill` or a later step fails, `path` keeps the content
/// that it had, and the temporary file goes.
pub fn write_with(path: &Path, fill: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
    let target = target(path);
    let tmp = temp_beside(&target);
    let done = put(&target, &tmp, fill);
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    done
}

fn put(target: &Path, tmp: &Path, fill: impl FnOnce(&mut File) -> io::Result<()>) -> io::Result<()> {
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
fn target(path: &Path) -> PathBuf {
    let Ok(link) = fs::read_link(path) else { return path.to_path_buf() };
    let named = if link.is_absolute() { link } else { path.parent().unwrap_or(Path::new("")).join(link) };
    fs::canonicalize(&named).unwrap_or(named)
}

/// A new hidden name in the folder of `target`: the tree and the file list skip it.
fn temp_beside(target: &Path) -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let name = target.file_name().map_or_else(Default::default, |n| n.to_string_lossy().into_owned());
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    target.with_file_name(format!(".{name}.zendo-{}-{n}.tmp", std::process::id()))
}

/// The lock of a file waits this many times this long for a second zendo (WRITE-17).
const LOCK_TRIES: u32 = 50;
const LOCK_PAUSE: Duration = Duration::from_millis(20);

/// The step that puts bytes on the disk; a test puts its own to stop a write halfway.
pub(crate) type Put<'a> = &'a dyn Fn(&Path, &[u8], Option<u32>) -> io::Result<()>;

/// A file of the user under the advisory lock of zendo (WRITE-17), for a write in place with a
/// backup (ADR 0029). The lock is on the file itself, so that no lock file lies in the folder of
/// the user; a file that is not there is made empty, and goes again when its write fails.
pub struct Locked {
    path: PathBuf,
    _file: File,
    made: bool,
}

/// Takes the lock of `path`. A second zendo that holds it longer than a second gives an error,
/// not a wait without end.
pub fn lock(path: &Path) -> io::Result<Locked> {
    let (file, made) = match OpenOptions::new().read(true).open(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => match OpenOptions::new().write(true).create_new(true).open(path) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => (File::open(path)?, false),
            made => (made?, true),
        },
        file => (file?, false),
    };
    for _ in 0..LOCK_TRIES {
        match file.try_lock() {
            Ok(()) => return Ok(Locked { path: path.to_path_buf(), _file: file, made }),
            Err(TryLockError::WouldBlock) => std::thread::sleep(LOCK_PAUSE),
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
    Err(io::Error::new(io::ErrorKind::WouldBlock, "a second zendo holds its lock"))
}

/// Writes `contents` in place over the file `path`, under its lock, as `Locked::write` does.
pub fn in_place(path: &Path, contents: impl AsRef<[u8]>) -> io::Result<()> {
    let locked = lock(path)?;
    let old = locked.read()?;
    locked.write(old.as_deref(), contents.as_ref())
}

impl Locked {
    /// The bytes of the file; none when there was no file before the lock.
    pub fn read(&self) -> io::Result<Option<Vec<u8>>> {
        if self.made {
            return Ok(None);
        }
        found(fs::read(&self.path))
    }

    /// Writes `contents` in place over the file that holds `old` (WRITE-8): the backup `name~`
    /// is on the disk first, then the file is truncated and written and synced, and then the
    /// backup goes. The file keeps its links, its owner and its permissions (WRITE-5).
    pub fn write(&self, old: Option<&[u8]>, contents: &[u8]) -> io::Result<()> {
        self.write_with(old, contents, &put_synced)
    }

    pub(crate) fn write_with(&self, old: Option<&[u8]>, contents: &[u8], put: Put) -> io::Result<()> {
        let backup = backup_of(&self.path);
        // A backup that this write did not make waits for a choice, or for the recovery of a
        // write that did not end: nothing writes over it or removes it (WRITE-26, WRITE-30).
        if found(fs::symlink_metadata(&backup))?.is_some() {
            return Err(io::Error::new(io::ErrorKind::AlreadyExists, format!("{} is there: compare it with the file, then delete it", name(&backup))));
        }
        if let Some(old) = old {
            back_up(&self.path, &backup, old, put)?;
        }
        if let Err(error) = put(&self.path, contents, None) {
            // The backup goes only when the file has its old content again; else it stays for
            // the next start (FAIL-2, WRITE-6, FAIL-7).
            undo(&self.path, old, put)?;
            drop_backup(&backup, old)?;
            return Err(error);
        }
        drop_backup(&backup, old)
    }
}

/// The backup of `path`: `name~` beside it.
pub(crate) fn backup_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push("~");
    PathBuf::from(name)
}

/// The backup is private from its first byte, and then takes the permissions of the file
/// (WRITE-5). A part of a backup is no version: it goes (WRITE-30).
fn back_up(path: &Path, backup: &Path, old: &[u8], put: Put) -> io::Result<()> {
    let made = put(backup, old, Some(0o600)).and_then(|()| fs::set_permissions(backup, fs::metadata(path)?.permissions()));
    if made.is_err() {
        let _ = fs::remove_file(backup);
    }
    made
}

/// Only the backup that this write made goes (WRITE-30).
fn drop_backup(backup: &Path, old: Option<&[u8]>) -> io::Result<()> {
    match old {
        Some(_) => found(fs::remove_file(backup)).map(drop),
        None => Ok(()),
    }
}

/// After a write that failed: the old content goes back in place, so that the file keeps its
/// identity; a file that was not there goes again (WRITE-6).
fn undo(path: &Path, old: Option<&[u8]>, put: Put) -> io::Result<()> {
    if found(fs::read(path))?.as_deref() == old {
        return Ok(());
    }
    match old {
        Some(content) => put(path, content, None),
        None => found(fs::remove_file(path)).map(drop),
    }
}

/// Writes `content` to the disk. `mode` is for a file that the call makes; a file that is there
/// keeps its own permissions.
pub(crate) fn put_synced(path: &Path, content: &[u8], mode: Option<u32>) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.create(true).truncate(true).write(true);
    if let Some(mode) = mode {
        options.mode(mode);
    }
    let mut file = options.open(path)?;
    file.write_all(content)?;
    file.sync_all()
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
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

#[cfg(test)]
#[path = "atomic_tests.rs"]
mod tests;
