//! The trash of zendo in `.zendo/trash` of the repository: whether it can keep the item of a
//! delete, and its cleaning (FILES-139 to FILES-142, FILES-144). The core decides; here the disk is
//! read and the oldest items go. The move into the trash and back is a rename of `perform_files`.
use crate::core::app::Refusal;
use crate::core::shared::{FileOp, Keep, trash};
use crate::setup::config::trust;
use crate::text::zendo_dir;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// The disk of a path, from its metadata; a test gives its own to stand for another disk.
pub(super) type Device = fn(&Path, &fs::Metadata) -> u64;

/// The disk of a path as the system tells it.
pub(super) const DEVICE: Device = |_, meta| meta.dev();

/// Whether the trash of the repository `root` can keep `path`, for the user whose trust covers the
/// folders `trusted` (FILES-139 to FILES-142).
pub(in crate::runtime) fn keep(trusted: &[PathBuf], root: &Path, path: &Path) -> Keep {
    keep_on(trusted, root, path, DEVICE)
}

/// `keep`, with the disk of each path from `device`. A path that cannot be read counts as kept:
/// its delete then fails and deletes nothing (FILES-145).
pub(super) fn keep_on(trusted: &[PathBuf], root: &Path, path: &Path, device: Device) -> Keep {
    // The place of the item on the disk: the folders above it as they are, the item itself as a
    // name, so that a link goes as a link (FILES-132).
    let real = path
        .parent()
        .and_then(|folder| fs::canonicalize(folder).ok())
        .map(|folder| folder.join(path.file_name().unwrap_or_default()));
    let (Some(real), Ok(meta)) = (real, fs::symlink_metadata(path)) else {
        return Keep::Trash;
    };
    // The folders of the trust as they are on the disk, as the place of the item (TRUST-3).
    let real_dir = |dir: &PathBuf| fs::canonicalize(dir).unwrap_or_else(|_| dir.clone());
    let trusted: Vec<PathBuf> = trusted.iter().map(real_dir).collect();
    if !trust::covers(&trusted, &real) {
        return Keep::Outside;
    }
    let trash = zendo_dir::trash(root);
    let there = trash
        .ancestors()
        .find_map(|at| Some((at, fs::metadata(at).ok()?)));
    if there.is_some_and(|(at, there)| device(at, &there) != device(path, &meta)) {
        return Keep::OtherDisk;
    }
    let disk = device(path, &meta);
    if size_over(path, &meta, trash::ITEM, (disk, device)) {
        return Keep::TooLarge;
    }
    Keep::Trash
}

/// The item of `path` holds more than `cap` bytes: the walk stops as soon as it is over, and goes
/// into no other disk and through no link (FILES-142).
fn size_over(path: &Path, meta: &fs::Metadata, cap: u64, disk: (u64, Device)) -> bool {
    let mut left = cap;
    over(path, meta, &mut left, disk).is_err()
}

/// Takes the size of `path` from `left`; an error once nothing is left.
fn over(path: &Path, meta: &fs::Metadata, left: &mut u64, disk: (u64, Device)) -> Result<(), ()> {
    *left = left.checked_sub(meta.len()).ok_or(())?;
    if !meta.is_dir() || (disk.1)(path, meta) != disk.0 {
        return Ok(());
    }
    let Ok(entries) = fs::read_dir(path) else {
        return Ok(());
    };
    entries.flatten().try_for_each(|entry| {
        let path = entry.path();
        fs::symlink_metadata(&path).map_or(Ok(()), |meta| over(&path, &meta, left, disk))
    })
}

/// The refusal of the delete `op` into the trash when the trash cannot keep its item now, although
/// the question said that it can: nothing is deleted (FILES-145).
pub(in crate::runtime) fn refused(
    trusted: &[PathBuf],
    root: &Path,
    op: &FileOp,
) -> Option<Refusal> {
    let (FileOp::Delete {
        path,
        trash: Some(_),
    }
    | FileOp::DeleteFolder {
        path,
        trash: Some(_),
    }
    | FileOp::DeleteAll {
        path,
        trash: Some(_),
        ..
    }) = op
    else {
        return None;
    };
    let why = match keep(trusted, root, path) {
        Keep::Trash => return None,
        Keep::Outside => "it is outside the folder you trusted".to_string(),
        Keep::OtherDisk => "it is on another disk than the trash".to_string(),
        Keep::TooLarge => format!("it holds more than {} now", trash::item_words()),
    };
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let said = format!("{name} cannot be kept for undo: {why}; nothing was deleted");
    Some(Refusal::Failed(said))
}

/// One folder of the trash, as zendo named it.
struct Slot {
    path: PathBuf,
    name: String,
    secs: i64,
}

/// Cleans the trash `trash`: the oldest items go while the trash holds more than `trash::TOTAL`;
/// the age of an item counts for nothing else. Gives the folders that it dropped, so that the undo
/// list marks their deletes (FILES-144). A folder of another name stays, and counts for nothing.
pub(in crate::runtime) fn clean(trash: &Path) -> io::Result<Vec<PathBuf>> {
    let mut slots = match fs::read_dir(trash) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        entries => slots(entries?),
    };
    slots.sort_by(|a, b| (a.secs, &a.name).cmp(&(b.secs, &b.name)));
    let sizes: Vec<u64> = slots.iter().map(|slot| size(&slot.path)).collect();
    let mut total: u64 = sizes.iter().sum();
    let mut dropped = Vec::new();
    for (slot, size) in slots.into_iter().zip(sizes) {
        if total <= trash::TOTAL {
            break;
        }
        fs::remove_dir_all(&slot.path)?;
        total -= size;
        dropped.push(slot.path);
    }
    Ok(dropped)
}

/// The folders of the trash that zendo named.
fn slots(entries: fs::ReadDir) -> Vec<Slot> {
    let slot = |entry: fs::DirEntry| {
        let name = entry.file_name().into_string().ok()?;
        let secs = zendo_dir::trash_secs(&name)?;
        zendo_dir::trash_depth(&name)?;
        Some(Slot {
            path: entry.path(),
            name,
            secs,
        })
    };
    entries.flatten().filter_map(slot).collect()
}

/// The bytes of the folder `path` with all that it holds, at most a little over `trash::TOTAL`.
fn size(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    let mut left = trash::TOTAL + 1;
    let _ = over(path, &meta, &mut left, (meta.dev(), DEVICE));
    trash::TOTAL + 1 - left
}

#[cfg(test)]
#[path = "perform_trash_tests.rs"]
mod tests;
