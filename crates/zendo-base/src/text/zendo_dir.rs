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
