//! The file tree on the disk: the notes folder and the named paths. The data of the tree, and what
//! it makes of its scans, are `core::shared::tree`; the walk of a scan, with the text check of a
//! file, is `runtime::platform::tree_walk`.
use crate::core::shared::tree::Scan;
use std::path::{Path, PathBuf};

pub mod worktree;

/// The markdown files of the notes folder of `scan`, relative to it (FILES-25).
pub fn notes_of(scan: &Scan) -> Vec<PathBuf> {
    scan.notes.as_deref().map(notes_in).unwrap_or_default()
}

/// The notes folder of `scan` and the folders in it, which a watch follows; hidden ones are
/// skipped.
pub fn notes_folders(scan: &Scan) -> Vec<PathBuf> {
    let Some(dir) = scan.notes.as_deref() else {
        return Vec::new();
    };
    let walk = ignore::WalkBuilder::new(dir)
        .hidden(true)
        .require_git(false)
        .build();
    walk.flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_dir()))
        .map(ignore::DirEntry::into_path)
        .collect()
}

/// The paths of the structure that are files now.
pub fn named_of(scan: &Scan) -> Vec<PathBuf> {
    scan.named
        .iter()
        .filter(|rel| scan.root.join(rel).is_file())
        .cloned()
        .collect()
}

/// The markdown files of the notes folder `dir`, relative to it; hidden files are skipped.
fn notes_in(dir: &Path) -> Vec<PathBuf> {
    let walk = ignore::WalkBuilder::new(dir)
        .hidden(true)
        .require_git(false)
        .build();
    let mut files: Vec<PathBuf> = walk
        .flatten()
        .filter(|e| {
            e.file_type().is_some_and(|t| t.is_file())
                && e.path().extension().is_some_and(|x| x == "md")
        })
        .filter_map(|e| e.path().strip_prefix(dir).ok().map(Path::to_path_buf))
        .collect();
    files.sort();
    files
}
