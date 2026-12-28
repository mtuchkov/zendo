//! The write in place with a backup (ADR 0029, WRITE-5, WRITE-6, WRITE-8, WRITE-26, WRITE-30,
//! FAIL-2, FAIL-7), under the lock of `lock.rs`.
use std::fs::{self, File, OpenOptions, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

use super::{found, name};
use std::os::unix::fs as unix_fs;

/// A file of the user under the advisory lock of zendo (WRITE-17), for a write in place with a
/// backup (ADR 0029).
pub struct Locked {
    /// The file that a write changes: for a link, the file that the link names.
    pub(super) path: PathBuf,
    /// `name~~` beside the file that a write changes (S71-17).
    pub(super) backup: PathBuf,
    /// The backup is not in the folder of the name that the user gave: a message names it with
    /// its folder (S71-25).
    far: bool,
    _lock: File,
}

/// A program that a thread of zendo starts holds a copy of each open file of the process from its
/// fork to its exec, and `flock` lets go only when the last copy closes: the end of a write lets
/// the lock go by name, for every copy, so that no look takes its backup for a write that runs
/// (WRITE-17, WRITE-23).
impl Drop for Locked {
    fn drop(&mut self) {
        let _ = self._lock.unlock();
    }
}

/// A step of a write in place on the disk. A test puts its own disk to stop a write halfway, to
/// make a backup in the way, or to see the order of the steps.
#[derive(Debug)]
pub enum Step<'a> {
    /// A new backup with the content: never a file that is there (WRITE-26, WRITE-30), private
    /// from its first byte (WRITE-5).
    Backup(&'a Path, &'a [u8]),
    /// The content in place in the file, which keeps its identity (WRITE-5, WRITE-8).
    Put(&'a Path, &'a [u8]),
    /// The names in the folder of the path on the disk: the backup is there before the file
    /// changes, and gone after a write that ended (FAIL-7, WRITE-26).
    Folder(&'a Path),
    /// A second name, the second path, for the file of the first path; never a name that is there
    /// (S74-8).
    Link(&'a Path, &'a Path),
}

pub type Disk<'a> = &'a dyn Fn(Step) -> io::Result<()>;

/// The steps on the disk, synced: when a step ends, its data is on the disk.
pub fn disk(step: Step) -> io::Result<()> {
    let write =
        |mut file: File, content: &[u8]| file.write_all(content).and_then(|()| file.sync_all());
    match step {
        Step::Backup(path, content) => write(
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(path)?,
            content,
        ),
        Step::Put(path, content) => write(
            OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(path)?,
            content,
        ),
        Step::Link(from, to) => fs::hard_link(from, to),
        Step::Folder(path) => match File::open(
            path.parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new(".")),
        )
        .and_then(|f| f.sync_all())
        {
            // A file system that cannot sync a folder orders its names itself.
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::InvalidInput | io::ErrorKind::Unsupported
                ) =>
            {
                Ok(())
            }
            synced => synced,
        },
    }
}

/// Writes `contents` in place over the file `path`, under its lock in `locks`, as
/// `Locked::write` does.
pub fn in_place(locks: &Path, path: &Path, contents: impl AsRef<[u8]>) -> io::Result<()> {
    let locked = super::lock(locks, path)?;
    let old = locked.read()?;
    locked.write(old.as_deref(), contents.as_ref())
}

impl Locked {
    /// Whether the lock file of `path` in `locks` is still the file that this lock holds: a
    /// zendo that removed it meanwhile left this lock on a file that no other zendo opens (DOC-41).
    pub fn is_current(&self, locks: &Path, path: &Path) -> bool {
        super::lock::current(&self._lock, locks, path)
    }

    pub(super) fn new(path: PathBuf, backup: PathBuf, far: bool, lock: File) -> Self {
        Self {
            path,
            backup,
            far,
            _lock: lock,
        }
    }

    /// The name of `path` in a message: with its folder when the backup is far from the name
    /// that the user gave (FAIL-6, S71-25).
    pub(super) fn shown(&self, path: &Path) -> String {
        if self.far {
            path.display().to_string()
        } else {
            name(path)
        }
    }

    /// The bytes of the file; none when there is no file. A backup that waits is an error: the
    /// file may be half written, and only the recovery may read it as a version (WRITE-26).
    pub fn read(&self) -> io::Result<Option<Vec<u8>>> {
        no_backup(&self.backup, &self.shown(&self.backup))?;
        found(fs::read(&self.path))
    }

    /// Writes `contents` in place over the file that holds `old` (WRITE-8): the backup `name~~`
    /// is on the disk first, then the file is truncated and written and synced, and then the
    /// backup goes. The file keeps its links, its owner and its permissions (WRITE-5).
    pub fn write(&self, old: Option<&[u8]>, contents: &[u8]) -> io::Result<()> {
        self.write_with(old, contents, &disk)
    }

    pub fn write_with(&self, old: Option<&[u8]>, contents: &[u8], disk: Disk) -> io::Result<()> {
        super::stop::alive()?;
        no_backup(&self.backup, &self.shown(&self.backup))?;
        no_link_to_no_file(&self.backup)?;
        if let Some(old) = old {
            self.back_up(old, disk)?;
        }
        if let Err(error) = disk(Step::Put(&self.path, contents)) {
            // The backup goes only when the file has its old content again; else it stays for
            // the next start (FAIL-2, WRITE-6, FAIL-7).
            if let Err(failed) = restore(&self.path, old, disk) {
                return Err(self.half_written(&error, &failed));
            }
            self.drop_backup(old, disk)?;
            return Err(error);
        }
        self.drop_backup(old, disk)
    }

    /// The backup gets the group and the permissions of the file (WRITE-5), and is on the disk
    /// before the file changes. A backup that came in the meantime is not this write's: it stays
    /// (WRITE-30). A part of a backup is no version: it goes.
    fn back_up(&self, old: &[u8], disk: Disk) -> io::Result<()> {
        match disk(Step::Backup(&self.backup, old)) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                return Err(waits(&self.shown(&self.backup)));
            }
            made => made,
        }
        .and_then(|()| same_access(&self.path, &self.backup))
        .and_then(|()| disk(Step::Folder(&self.backup)))
        .inspect_err(|_| drop(fs::remove_file(&self.backup)))
    }

    /// Only the backup that this write made goes (WRITE-30), and its name goes from the disk.
    fn drop_backup(&self, old: Option<&[u8]>, disk: Disk) -> io::Result<()> {
        if old.is_none() {
            return Ok(());
        }
        found(fs::remove_file(&self.backup))?;
        disk(Step::Folder(&self.backup))
    }

    /// The write and the restore failed: the message says what the two files hold and the step
    /// for the user (FAIL-6, FAIL-7).
    fn half_written(&self, error: &io::Error, failed: &io::Error) -> io::Error {
        let (file, backup) = (self.shown(&self.path), self.shown(&self.backup));
        io::Error::new(
            error.kind(),
            format!(
                "half written ({error}; the restore: {failed}): {backup} holds the content from before the write; copy it over {file}, then delete {backup}"
            ),
        )
    }
}

/// The backup of `path`: `name~~` beside it. Not `name~`: Emacs keeps that file and vim makes it
/// during its write, and a backup of another editor would stop each write (WRITE-8).
pub fn backup_of(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push("~~");
    PathBuf::from(name)
}

/// `path` is a backup `name~~` of zendo: the file tree, find, the git status and the watch of the
/// folder do not show it, and do not take it as a change from outside (WRITE-24). The `name~` of
/// another editor is a file of the user.
pub fn is_backup(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name.as_encoded_bytes().ends_with(b"~~") && name.len() > 2)
}

/// A backup that this write did not make waits for a choice, or for the recovery of a write
/// that did not end: nothing writes over it or removes it (WRITE-26, WRITE-30). A `name~~` that is
/// a link to no file is no backup (WRITE-40). A look at the name that fails stops the write with
/// its own error (FAIL-6).
fn no_backup(backup: &Path, shown: &str) -> io::Result<()> {
    found(fs::symlink_metadata(backup))?;
    if super::holds_backup(backup) {
        Err(waits(shown))
    } else {
        Ok(())
    }
}

/// Before a write of the file or of its backup, under its lock: a `name~~` that is a link to no
/// file goes, only the link, never the file (WRITE-40). A removal that fails fails the write with
/// its error, and the file keeps its text (FAIL-2).
pub(super) fn no_link_to_no_file(backup: &Path) -> io::Result<()> {
    if to_no_file(backup) {
        found(fs::remove_file(backup))?;
    }
    Ok(())
}

/// Whether `path` is a link to no file, also through a file: a link to itself, or one that zendo
/// may not follow, is not.
pub(super) fn to_no_file(path: &Path) -> bool {
    let link = fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink());
    link && fs::metadata(path).is_err_and(|e| super::no_file(&e))
}

/// A backup of zendo, named `name`, with its folder when it is not beside the name that the user
/// gave, is there: of a write of zendo that did not end, or of a conflict (WRITE-23, WRITE-19).
/// No view lists it (WRITE-24): the message says where it is and the step (FAIL-6, S73-5).
pub(super) fn waits(name: &str) -> io::Error {
    let file = name.strip_suffix("~~").unwrap_or(name);
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!(
            "{name} holds a version of {file} from a write of zendo that did not end or from a conflict: open {file} in zendo to choose the version that stays, or compare the two outside zendo and delete {name}"
        ),
    )
}

/// The backup takes the group of the file, where the user may give it, and the permissions of
/// the file; with another group, the group gets no access (WRITE-5).
pub(super) fn same_access(path: &Path, backup: &Path) -> io::Result<()> {
    let meta = fs::metadata(path)?;
    let mut mode = meta.permissions().mode();
    if unix_fs::chown(backup, None, Some(meta.gid())).is_err() {
        mode &= !0o070;
    }
    fs::set_permissions(backup, Permissions::from_mode(mode))
}

/// After a write that failed: the old content goes back in place, so that the file keeps its
/// identity; a file that was not there goes again (WRITE-6).
fn restore(path: &Path, old: Option<&[u8]>, disk: Disk) -> io::Result<()> {
    if found(fs::read(path))?.as_deref() == old {
        return Ok(());
    }
    match old {
        Some(content) => disk(Step::Put(path, content)),
        None => found(fs::remove_file(path)).map(drop),
    }
}

#[cfg(test)]
#[path = "in_place_tests.rs"]
mod tests;
