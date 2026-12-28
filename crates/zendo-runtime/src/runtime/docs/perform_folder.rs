//! The count and the delete of a folder with all that it holds, for the delete of the file tree
//! (FILES-127, FILES-129 to FILES-132). The core decides; here the disk is read and changed.
use crate::atomic;
use crate::core::app::Refusal;
use crate::core::shared::FolderCount;
use crate::core::shared::tree::{Scan, Want};
use crate::runtime::platform::tree_walk::Walk;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{fs, io, iter};

/// One thing in a folder: a file, a link or a folder.
struct Entry {
    path: PathBuf,
    dir: bool,
    len: u64,
    modified: Option<SystemTime>,
}

/// What the folder `path` of the repository `root` holds, or why it could not be read: the
/// files of the text view of the tree count as shown, the rest as hidden (FILES-127).
pub(in crate::runtime) fn count(root: &Path, path: &Path) -> Result<FolderCount, String> {
    let entries =
        entries(path).map_err(|error| format!("could not read {}/: {error}", name(path)))?;
    let files = entries.iter().filter(|entry| !entry.dir).count();
    let scan = Scan {
        root: root.to_path_buf(),
        want: Want::Under {
            under: path.to_path_buf(),
            text: true,
        },
        notes: None,
        named: Vec::new(),
    };
    let shown = Walk::of(&scan).map_or(0, |walk| walk.all().files.len());
    Ok(FolderCount {
        files,
        folders: entries.len() - files,
        hidden: files.saturating_sub(shown),
        print: print(&entries),
    })
}

/// Deletes the folder `path` with all that it holds, while it holds what the question counted
/// (`asked`): else nothing goes (FILES-130), and nothing goes while a backup in it waits
/// (FILES-129). A link goes as a link (FILES-132). The files go first, then the folders from the
/// deepest. Before each removal zendo must be `alive` (FAIL-9); at the first failure the rest
/// stays, and the refusal says how far it came (FILES-131).
pub(in crate::runtime) fn delete_all(
    path: &Path,
    asked: &FolderCount,
    alive: &dyn Fn() -> io::Result<()>,
) -> Result<(), Refusal> {
    let failed = |error: io::Error| Refusal::Failed(error.to_string());
    let entries = entries(path).map_err(failed)?;
    if print(&entries) != asked.print {
        return Err(Refusal::Changed);
    }
    let (dirs, files): (Vec<&Entry>, Vec<&Entry>) = entries.iter().partition(|entry| entry.dir);
    if let Some(waits) = files.iter().find_map(|file| backup_waits(&file.path)) {
        return Err(waits);
    }
    let total = files.len();
    let stopped = |done: usize, error: io::Error| {
        let left = total - done;
        let what = format!(
            "stopped after {done} of {total} files, {left} left in {}/",
            name(path)
        );
        Refusal::Failed(format!("{what}: {error}"))
    };
    let remove = |remove: fn(&Path) -> io::Result<()>, at: &Path| alive().and_then(|()| remove(at));
    files.iter().enumerate().try_for_each(|(done, file)| {
        remove(|at| fs::remove_file(at), &file.path).map_err(|e| stopped(done, e))
    })?;
    let folders = dirs.iter().rev().map(|dir| dir.path.as_path());
    folders
        .chain(iter::once(path))
        .try_for_each(|dir| remove(|at| fs::remove_dir(at), dir).map_err(|e| stopped(total, e)))
}

/// The refusal for the file `path` while a backup waits for the choice of the user: its own
/// `path~~`, or `path` itself as a backup `name~~`, also when `name` is gone (FILES-129, S73-9).
/// The refusal names the file of the backup, so that the question of the backup can show.
fn backup_waits(path: &Path) -> Option<Refusal> {
    if let Some(why) = atomic::backup_waits(path) {
        let why = why.to_string();
        return Some(Refusal::Waits {
            path: path.to_path_buf(),
            why,
        });
    }
    let backup = atomic::is_backup(path) && atomic::holds_backup(path);
    backup.then(|| {
        let file = path
            .file_name()
            .and_then(|n| n.to_str()?.strip_suffix("~~"));
        Refusal::Waits {
            path: file.map_or_else(|| path.to_path_buf(), |file| path.with_file_name(file)),
            why: format!("the backup {} waits for a choice", name(path)),
        }
    })
}

/// All that the folder `path` holds, at any depth, in path order. A link is an entry of its
/// own, and the walk does not follow it (FILES-132); `path` itself must be a folder, not a link
/// to one.
fn entries(path: &Path) -> io::Result<Vec<Entry>> {
    if !fs::symlink_metadata(path)?.is_dir() {
        let not = format!("{}/ is not a folder", name(path));
        return Err(io::Error::new(io::ErrorKind::NotADirectory, not));
    }
    let mut out = Vec::new();
    walk(path, &mut out)?;
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

fn walk(dir: &Path, out: &mut Vec<Entry>) -> io::Result<()> {
    fs::read_dir(dir)?.try_for_each(|entry| {
        let path = entry?.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.is_dir() {
            walk(&path, out)?;
        }
        out.push(Entry {
            dir: meta.is_dir(),
            len: meta.len(),
            modified: meta.modified().ok(),
            path,
        });
        Ok(())
    })
}

/// The hash of the paths, the kinds, and the sizes and the times of the last change of the files
/// of `entries`; those of a folder are left out, since a file system changes them with its
/// entries (FILES-130).
fn print(entries: &[Entry]) -> u64 {
    let mut hasher = DefaultHasher::new();
    entries.iter().for_each(|entry| {
        let file = (!entry.dir).then_some((entry.len, entry.modified));
        (&entry.path, entry.dir, file).hash(&mut hasher);
    });
    hasher.finish()
}

/// The name of a folder for a message: the user knows where it is (FAIL-6).
fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
#[path = "perform_folder_tests.rs"]
mod tests;
