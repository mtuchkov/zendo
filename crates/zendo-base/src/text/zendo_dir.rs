//! The places of the files of zendo in a repository.
use std::path::{Path, PathBuf};

pub fn dir(root: &Path) -> PathBuf {
    root.join(".zendo")
}

/// The start instructions of the repository: the text that each agent session of a thread gets
/// at its start, when the user wrote one (CLAUDE-9).
pub fn instructions_file(root: &Path) -> PathBuf {
    dir(root).join("instructions_on_session_start.md")
}

/// The old name of the start instructions, which zendo no longer reads (CLAUDE-85).
pub fn old_prompt_file(root: &Path) -> PathBuf {
    dir(root).join("prompt.md")
}
