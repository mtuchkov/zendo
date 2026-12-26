//! A disk in memory for the unit tests of the docs group that answer as the runtime does
//! (FILES-79): such a test makes, reads, lists and removes the files of its repository here, and
//! answers the core from them, as the runtime answers from the disk. The core reads no disk, also
//! in a test (CORE-1, ADR 0049). Each thread of a test has a disk of its own; a test clears the
//! folder of its repository first, so a test that runs after it on the same thread finds nothing.
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use zendo_test_support::testing;

/// The files with their texts and the times of their last writes, and the folders.
#[derive(Default)]
struct Disk {
    files: BTreeMap<PathBuf, (String, SystemTime)>,
    dirs: BTreeSet<PathBuf>,
    last: Option<SystemTime>,
}

thread_local! {
    static DISK: RefCell<Disk> = RefCell::default();
}

/// The error of a path that is not there.
fn missing(path: &Path) -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, path.display().to_string())
}

/// Removes the folder `dir` and everything in it.
pub(super) fn remove_dir_all(dir: impl AsRef<Path>) {
    let dir = dir.as_ref();
    DISK.with_borrow_mut(|disk| {
        disk.files.retain(|path, _| !path.starts_with(dir));
        disk.dirs.retain(|path| !path.starts_with(dir));
    });
}

/// Makes the folder `dir` and each folder above it.
pub(super) fn create_dir_all(dir: impl AsRef<Path>) -> io::Result<()> {
    let dir = dir.as_ref();
    DISK.with_borrow_mut(|disk| disk.dirs.extend(dir.ancestors().map(Path::to_path_buf)));
    Ok(())
}

/// Writes `text` to the file `path` in a folder that is there; the time of the write is now, and
/// later than the write before it, as a disk gives it.
pub(super) fn write(path: impl AsRef<Path>, text: impl AsRef<str>) -> io::Result<()> {
    let path = path.as_ref();
    let now = SystemTime::from(testing::clock().1);
    DISK.with_borrow_mut(|disk| {
        let parent = path.parent().unwrap_or(Path::new(""));
        if !disk.dirs.contains(parent) {
            return Err(missing(parent));
        }
        let at = disk
            .last
            .map_or(now, |last| now.max(last + Duration::from_micros(1)));
        disk.last = Some(at);
        disk.files
            .insert(path.to_path_buf(), (text.as_ref().to_string(), at));
        Ok(())
    })
}

/// The text of the file `path`.
pub(super) fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    let path = path.as_ref();
    DISK.with_borrow(|disk| disk.files.get(path).map(|(text, _)| text.clone()))
        .ok_or_else(|| missing(path))
}

/// The time of the last write of the file `path`.
pub(super) fn modified(path: impl AsRef<Path>) -> io::Result<SystemTime> {
    let path = path.as_ref();
    DISK.with_borrow(|disk| disk.files.get(path).map(|(_, at)| *at))
        .ok_or_else(|| missing(path))
}

/// Removes the file `path`.
pub(super) fn remove_file(path: impl AsRef<Path>) -> io::Result<()> {
    let path = path.as_ref();
    DISK.with_borrow_mut(|disk| disk.files.remove(path).map(drop))
        .ok_or_else(|| missing(path))
}

/// The file or the folder `path` is there.
pub(super) fn exists(path: impl AsRef<Path>) -> bool {
    let path = path.as_ref();
    DISK.with_borrow(|disk| disk.files.contains_key(path) || disk.dirs.contains(path))
}

/// `path` is a folder.
pub(super) fn is_dir(path: impl AsRef<Path>) -> bool {
    DISK.with_borrow(|disk| disk.dirs.contains(path.as_ref()))
}

/// The files and the folders in the folder `dir`, by their paths.
pub(super) fn read_dir(dir: impl AsRef<Path>) -> io::Result<Vec<PathBuf>> {
    let dir = dir.as_ref();
    DISK.with_borrow(|disk| {
        if !disk.dirs.contains(dir) {
            return Err(missing(dir));
        }
        let files = disk.files.keys();
        let found = files
            .chain(&disk.dirs)
            .filter(|path| path.parent() == Some(dir));
        Ok(found.cloned().collect())
    })
}
