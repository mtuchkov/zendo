//! The disk for the undo of the file tree: whether the trash keeps an item, the identity of the
//! item of an action, and whether the disk still fits an action before its undo (FILES-136 to
//! FILES-139). The core decides the words and what follows; here the disk is read, and nothing
//! changes but the cleaning of the trash.
use crate::core::shared::library_io::News;
use crate::core::shared::{FileId, TreeEntry, Undo, UndoFact};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// What the folder `path` of the repository `root` holds, with the files that the view of the tree
/// shows (`text`: the text files of every kind, else markdown files), and whether the trash keeps
/// it, for the question of its delete (FILES-127, FILES-139).
pub(in crate::runtime) fn counted(
    trusted: &[PathBuf],
    ticket: u64,
    (root, path): (PathBuf, PathBuf),
    text: bool,
) -> News {
    News::FolderCounted {
        ticket,
        count: super::perform_folder::count(&root, &path, text),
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
        fact: fits(&entry),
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

/// What the disk holds for the undo of the action `entry`, as a fact: the item of a delete must
/// have in the trash the identity, the size and the time of change of the entry; a renamed, moved
/// or new item only its identity (FILES-138). The library words it.
pub(in crate::runtime) fn fits(entry: &TreeEntry) -> UndoFact {
    let item = item_of(&entry.undo);
    let deleted = matches!(entry.undo, Undo::Deleted { .. });
    let same = |id: Option<FileId>| match (id, entry.id) {
        (Some(now), Some(then)) if deleted => now.same(&then),
        (Some(now), Some(then)) => now.same_item(&then),
        (now, None) => now.is_some(),
        (None, Some(_)) => false,
    };
    let (now, place) = (id_of(item), place_of(&entry.undo).map(id_of));
    match (&entry.undo, now, place) {
        (Undo::Deleted { path, .. }, None, Some(Some(_))) if same(id_of(path)) => UndoFact::Back,
        (_, _, Some(Some(_))) => UndoFact::Taken,
        (_, None, _) => UndoFact::NotThere,
        (_, now, _) if !same(now) => UndoFact::Changed,
        (Undo::MadeFolder { .. }, _, _) => match holds(item) {
            Ok(true) => UndoFact::Full,
            Ok(false) => UndoFact::Fits,
            Err(error) => UndoFact::Unreadable(error.to_string()),
        },
        _ => UndoFact::Fits,
    }
}

/// The place that the undo of `undo` fills: where a deleted item goes back, where a moved one
/// was; none for a new file or folder.
fn place_of(undo: &Undo) -> Option<&Path> {
    match undo {
        Undo::Deleted { path, .. } => Some(path),
        Undo::Moved { old, .. } => Some(old),
        Undo::Made { .. } | Undo::MadeFolder { .. } => None,
    }
}

/// The folder `path` holds something.
fn holds(path: &Path) -> io::Result<bool> {
    Ok(fs::read_dir(path)?.next().is_some())
}

#[cfg(test)]
#[path = "perform_undo_tests.rs"]
mod tests;
