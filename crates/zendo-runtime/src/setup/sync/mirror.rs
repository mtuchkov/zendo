//! The copy of a folder of notes into the stage of the sync. Each note that changed since its copy
//! is read under the shared lock of the writer of zendo, for the short time of the read (WRITE-17):
//! the stage holds whole notes only, and git never reads a note that a write changes in place. The
//! stage is a folder of zendo itself, in `.git/zendo`: no file of the user changes here.
use crate::atomic;
use std::fs::{self, FileType, Metadata, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs as unix_fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// A copy of a note changed this recently gets a time that no note has (`put`): the clock of a
/// file system can give two writes of one note the same time.
pub(super) const RECENT: Duration = Duration::from_secs(2);

/// The stage folder `stage` gets the content of the folder of notes `real`: each changed file and
/// link, and no file that `real` does not have. A note that a write holds longer than the tries of
/// its lock stays as it was for this time. A backup `name~~` of zendo, a `.git` and a repository
/// inside are not copied, and the copy of a backup in the stage stays (WRITE-24). A note whose
/// backup waits may be half written: its copy stays as it is until the user chooses a version
/// (WRITE-23, B4B-33).
pub(super) fn mirror(real: &Path, stage: &Path, locks: &Path) -> io::Result<()> {
    // The folder is in the stage also with no note: git adds it as nothing, not as a name that
    // matches no file.
    fs::create_dir_all(stage)?;
    prune(real, stage)?;
    let changed: Vec<(PathBuf, FileType)> = entries(real)
        .into_iter()
        .filter(|(rel, kind)| !kind.is_dir() && !fresh(&real.join(rel), &stage.join(rel), kind))
        .collect();
    changed
        .iter()
        .try_for_each(|(rel, kind)| copy(&real.join(rel), &stage.join(rel), kind, locks))?;
    // A note that went away during the copies goes from the stage too (B4B-11).
    prune(real, stage)
}

/// The entries below `root` by their path from it: not the backups of zendo, a `.git`, or a
/// repository inside, and not the links that the walk would follow.
fn entries(root: &Path) -> Vec<(PathBuf, FileType)> {
    let nested = |e: &ignore::DirEntry| {
        e.depth() > 0 && e.file_type().is_some_and(|k| k.is_dir()) && e.path().join(".git").exists()
    };
    ignore::WalkBuilder::new(root)
        .standard_filters(false)
        .follow_links(false)
        .filter_entry(move |e| e.file_name() != ".git" && !nested(e))
        .build()
        .flatten()
        .filter(|e| e.depth() > 0 && !atomic::is_backup(e.path()))
        .filter_map(|e| {
            Some((
                e.path().strip_prefix(root).ok()?.to_path_buf(),
                e.file_type()?,
            ))
        })
        .collect()
}

/// Each entry of the stage that the folder of notes does not have as the same kind goes.
fn prune(real: &Path, stage: &Path) -> io::Result<()> {
    let same = |rel: &Path, kind: &FileType| {
        fs::symlink_metadata(real.join(rel)).is_ok_and(|m| kind_of(&m.file_type()) == kind_of(kind))
    };
    let gone: Vec<PathBuf> = entries(stage)
        .into_iter()
        .filter(|(rel, kind)| !same(rel, kind))
        .map(|(rel, _)| stage.join(rel))
        .collect();
    gone.iter().try_for_each(|path| found(remove(path)))
}

/// 0 a folder, 1 a link, 2 a file or anything else.
fn kind_of(kind: &FileType) -> u8 {
    if kind.is_dir() {
        0
    } else if kind.is_symlink() {
        1
    } else {
        2
    }
}

fn remove(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path)?.is_dir() {
        true => fs::remove_dir_all(path),
        false => fs::remove_file(path),
    }
}

/// A file or a folder that is not there is no failure.
fn found(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// The copy in the stage is as the file: a link with the same target, a file of the same size and
/// time.
fn fresh(real: &Path, stage: &Path, kind: &FileType) -> bool {
    let Ok(copy) = fs::symlink_metadata(stage) else {
        return false;
    };
    if kind.is_symlink() {
        return copy.file_type().is_symlink()
            && fs::read_link(real).ok() == fs::read_link(stage).ok();
    }
    let same = |m: Metadata| m.len() == copy.len() && m.modified().ok() == copy.modified().ok();
    copy.is_file() && fs::symlink_metadata(real).is_ok_and(same)
}

fn copy(real: &Path, stage: &Path, kind: &FileType, locks: &Path) -> io::Result<()> {
    if let Some(folder) = stage.parent() {
        fs::create_dir_all(folder)?;
    }
    if kind.is_symlink() {
        let target = match fs::read_link(real) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
            target => target?,
        };
        found(remove(stage))?;
        return unix_fs::symlink(target, stage);
    }
    if !kind.is_file() {
        return Ok(());
    }
    let Some(held) = atomic::hold(locks, real)? else {
        return Ok(());
    };
    // Under the lock no write runs: a backup beside the note is of a write that did not end. A
    // `name~~` that links to no file is no backup (WRITE-40).
    if atomic::holds_backup(&atomic::backup_for(real)) {
        return Ok(());
    }
    let read = fs::read(real).and_then(|bytes| Ok((bytes, fs::metadata(real)?)));
    drop(held);
    match read {
        Ok((bytes, meta)) => put(stage, &bytes, &meta),
        // The note went: the prune after the copies takes it from the stage.
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// The copy `stage` gets `bytes`, the permissions of the note for git (the owner can always write
/// the copy), and its time, unless the note changed just now. A link or a folder in its place goes
/// first: no write goes through a link. The copy is a file of zendo: a copy that stops halfway has
/// another time than the note and is copied again.
fn put(stage: &Path, bytes: &[u8], meta: &Metadata) -> io::Result<()> {
    if fs::symlink_metadata(stage).is_ok_and(|m| !m.is_file()) {
        remove(stage)?;
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(stage)?;
    file.write_all(bytes)?;
    file.set_permissions(fs::Permissions::from_mode((meta.mode() & 0o7777) | 0o600))?;
    let time = meta.modified()?;
    // A copy of a note of just now gets a time of the next day: no note has it, so the next copy
    // reads the note again, and git, which takes a file newer than its index as changed, reads
    // the copy (B4B-73). The time 0 would hide a save of the same size in the same second.
    let recent = SystemTime::now()
        .duration_since(time)
        .map_or(true, |age| age < RECENT);
    file.set_modified(if recent {
        SystemTime::now() + Duration::from_secs(86_400)
    } else {
        time
    })
}

#[cfg(test)]
#[path = "mirror_tests.rs"]
mod tests;
