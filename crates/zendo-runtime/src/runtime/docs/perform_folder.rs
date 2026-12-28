//! The count and the delete of a folder with all that it holds, for the delete of the file tree
//! (FILES-127, FILES-130 to FILES-132). The core decides; here the disk is read and changed.
use crate::atomic;
use crate::core::app::Refusal;
use crate::core::shared::FolderCount;
use crate::core::shared::tree::{Scan, Want};
use crate::runtime::platform::tree_walk::Walk;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::{fs, io, iter};

/// One thing in a folder: a file, a link or a folder.
struct Entry {
    path: PathBuf,
    dir: bool,
    len: u64,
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
/// (`asked`): else nothing goes (FILES-130), and nothing goes while a file in it has a backup
/// that waits (FILES-129). A link goes as a link (FILES-132). The files go first, then the
/// folders from the deepest; at the first failure the rest stays, and the refusal says how far
/// it came (FILES-131).
pub(in crate::runtime) fn delete_all(path: &Path, asked: &FolderCount) -> Result<(), Refusal> {
    let failed = |error: io::Error| Refusal::Failed(error.to_string());
    let entries = entries(path).map_err(failed)?;
    if print(&entries) != asked.print {
        return Err(Refusal::Changed);
    }
    let (dirs, files): (Vec<&Entry>, Vec<&Entry>) = entries.iter().partition(|entry| entry.dir);
    if let Some((file, why)) = files
        .iter()
        .find_map(|file| atomic::backup_waits(&file.path).map(|why| (file, why)))
    {
        let why = why.to_string();
        return Err(Refusal::Waits {
            path: file.path.clone(),
            why,
        });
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
    files
        .iter()
        .enumerate()
        .try_for_each(|(done, file)| fs::remove_file(&file.path).map_err(|e| stopped(done, e)))?;
    let folders = dirs.iter().rev().map(|dir| dir.path.as_path());
    folders
        .chain(iter::once(path))
        .try_for_each(|dir| fs::remove_dir(dir).map_err(|e| stopped(total, e)))
}

/// All that the folder `path` holds, at any depth, in path order. A link is an entry of its
/// own, and the walk does not follow it (FILES-132).
fn entries(path: &Path) -> io::Result<Vec<Entry>> {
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
            path,
        });
        Ok(())
    })
}

/// The hash of the paths, the kinds and the sizes of the files of `entries`; the size of a folder
/// is left out, since a file system can keep it after its entries change.
fn print(entries: &[Entry]) -> u64 {
    let mut hasher = DefaultHasher::new();
    entries.iter().for_each(|entry| {
        let len = if entry.dir { 0 } else { entry.len };
        (&entry.path, entry.dir, len).hash(&mut hasher);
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
