//! The file tree on the disk: the notes folder, the named paths and the text check of a file. The
//! data of the tree, and what it makes of its scans, are `core::shared::tree`; the walk of a scan is
//! `runtime::platform::tree_walk`.
use crate::core::shared::tree::Scan;
use std::path::{Path, PathBuf};
use std::{fs, str};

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

/// The text view lists a file up to this size.
const TEXT_MAX: u64 = 2 << 20;

/// A text file: not too large, and its head is UTF-8 without a NUL byte.
pub fn is_text(p: &Path) -> bool {
    use std::io::Read;
    let small = fs::metadata(p).is_ok_and(|m| m.len() <= TEXT_MAX);
    let mut head = Vec::with_capacity(4096);
    let read = small
        && fs::File::open(p)
            .and_then(|f| f.take(4096).read_to_end(&mut head))
            .is_ok();
    // A char may be cut at the end of the head: that is no error.
    read && !head.contains(&0)
        && str::from_utf8(&head).map_or_else(|e| e.error_len().is_none(), |_| true)
}
