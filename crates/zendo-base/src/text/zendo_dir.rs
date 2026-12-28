//! The places of the files of zendo in a repository.
use std::path::{Path, PathBuf};

pub fn dir(root: &Path) -> PathBuf {
    root.join(".zendo")
}

/// The prompt file of the repository: the text that starts each new thread, when the user wrote
/// one.
pub fn prompt_file(root: &Path) -> PathBuf {
    dir(root).join("prompt.md")
}

/// The trash of zendo in the repository `root`: a delete of the file tree moves the item there,
/// so that `tree.undo` can bring it back (FILES-137).
pub fn trash(root: &Path) -> PathBuf {
    dir(root).join("trash")
}

/// The name of a new folder of the trash, made at `secs` seconds since 1970 as the `n`th of the
/// run, and the path of the item `path` in it: from the root `root` when it is inside it, else from
/// the top of the disk (`r`). The number of the parts of that path ends the name; the time orders
/// the cleaning (FILES-137, FILES-144).
pub fn trash_slot(root: &Path, path: &Path, (secs, n): (i64, u64)) -> (String, PathBuf) {
    let (mark, rel) = match path.strip_prefix(root) {
        Ok(rel) => ("", rel.to_path_buf()),
        Err(_) => ("r", path.components().skip(1).collect()),
    };
    let depth = rel.components().count();
    (format!("{secs}-{n}-{mark}{depth}"), rel)
}

/// The time of the folder `slot` of the trash, in seconds since 1970, from its name; none for a
/// name of another form (FILES-144).
pub fn trash_secs(slot: &str) -> Option<i64> {
    slot.split('-').next()?.parse().ok()
}

/// The number of the parts of the path of the item of the folder `slot` of the trash, from its
/// name; none for a name of another form.
pub fn trash_depth(slot: &str) -> Option<usize> {
    let last = slot.splitn(3, '-').nth(2)?;
    last.strip_prefix('r').unwrap_or(last).parse().ok()
}

#[cfg(test)]
#[path = "zendo_dir_tests.rs"]
mod tests;
