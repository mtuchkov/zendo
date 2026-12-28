//! The disk for the undo of the file tree: whether the trash keeps an item, the identity of the
//! item of an action, and whether the disk still fits an action before its undo (FILES-136 to
//! FILES-139). The core decides the words of the question; here the disk is read, and nothing
//! changes but the cleaning of the trash.
use crate::core::shared::library_io::News;
use crate::core::shared::{FileId, TreeEntry, Undo};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// What the folder `path` of the repository `root` holds, and whether the trash keeps it, for the
/// question of its delete (FILES-127, FILES-139).
pub(in crate::runtime) fn counted(trusted: &[PathBuf], root: PathBuf, path: PathBuf) -> News {
    News::FolderCounted {
        count: super::perform_folder::count(&root, &path),
        keep: super::perform_trash::keep(trusted, &root, &path),
        path,
    }
}

/// Whether the trash of `root` keeps `path`, for the question of its delete (FILES-139).
pub(in crate::runtime) fn kept(trusted: &[PathBuf], root: PathBuf, path: PathBuf) -> News {
    News::KeepChecked {
        keep: super::perform_trash::keep(trusted, &root, &path),
        path,
    }
}

/// The cleaning of the trash, with the folders that it dropped (FILES-144).
pub(in crate::runtime) fn cleaned(trash: &Path) -> News {
    News::TrashCleaned(super::perform_trash::clean(trash).map_err(|e| e.to_string()))
}

/// The identity of the item of the action `undo` of the workspace `ws` (FILES-136).
pub(in crate::runtime) fn identified(undo: Undo, ws: usize) -> News {
    News::Identified {
        id: id_of(item_of(&undo)),
        undo,
        ws,
    }
}

/// Whether the disk fits the action `entry` for its undo (FILES-138).
pub(in crate::runtime) fn checked(entry: TreeEntry) -> News {
    News::UndoChecked {
        fits: fits(&entry),
        entry,
    }
}

/// The identity of the item at `path`; none when it cannot be read. A link counts as itself.
pub(in crate::runtime) fn id_of(path: &Path) -> Option<FileId> {
    let meta = fs::symlink_metadata(path).ok()?;
    Some(FileId {
        dev: meta.dev(),
        ino: meta.ino(),
        size: meta.len(),
        mtime_ns: meta.mtime() * 1_000_000_000 + meta.mtime_nsec(),
        dir: meta.is_dir(),
    })
}

/// The item of the action `undo` after it: in the trash for a delete, at the new place for a
/// move, at its place for a new file or folder.
pub(in crate::runtime) fn item_of(undo: &Undo) -> &Path {
    match undo {
        Undo::Deleted { trashed, .. } => trashed,
        Undo::Moved { target, .. } => target,
        Undo::Made { path, .. } | Undo::MadeFolder { path } => path,
    }
}

/// Whether the disk fits the action `entry` for its undo; else why not, and whether the action
/// stays in the list: only while its place is taken (FILES-138).
pub(in crate::runtime) fn fits(entry: &TreeEntry) -> Result<(), (String, bool)> {
    let item = item_of(&entry.undo);
    let same = |id: Option<FileId>| match (id, entry.id) {
        (Some(now), Some(then)) => now.same(&then),
        (now, None) => now.is_some(),
        (None, Some(_)) => false,
    };
    let gone = |why: String| Err((why, false));
    match &entry.undo {
        Undo::Deleted { path, .. } => {
            let back = id_of(path).is_some_and(|_| id_of(item).is_none() && same(id_of(path)));
            match (id_of(item), id_of(path)) {
                _ if back => gone(format!("{} is back already", name(path))),
                (_, Some(_)) => Err((format!("{} is there", name(path)), true)),
                (None, None) => gone(format!("the trash does not hold {} any more", name(path))),
                (now, None) if !same(now) => gone(format!("{} changed in the trash", name(path))),
                _ => Ok(()),
            }
        }
        Undo::Moved { old, .. } => match id_of(item) {
            None => gone(format!("{} is not there", name(item))),
            now if !same(now) => gone(format!("{} changed since the move", name(item))),
            _ if id_of(old).is_some() => Err((format!("{} is there", name(old)), true)),
            _ => Ok(()),
        },
        Undo::Made { .. } => match id_of(item) {
            None => gone(format!("{} is not there", name(item))),
            now if !same(now) => gone(format!("{} changed since it was made", name(item))),
            _ => Ok(()),
        },
        Undo::MadeFolder { .. } => match (id_of(item), holds(item)) {
            (None, _) => gone(format!("{}/ is not there", name(item))),
            (now, _) if !same(now) => gone(format!("{}/ changed since it was made", name(item))),
            (_, Ok(true)) => gone(format!("the folder {}/ holds files now", name(item))),
            (_, Err(error)) => gone(format!("{}/: {error}", name(item))),
            _ => Ok(()),
        },
    }
}

/// The folder `path` holds something.
fn holds(path: &Path) -> io::Result<bool> {
    Ok(fs::read_dir(path)?.next().is_some())
}

/// The name of a file for a message: the user knows the folder (FAIL-6).
fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
#[path = "perform_undo_tests.rs"]
mod tests;
