//! The project structure file on the disk: its reading and its checks (the data are
//! `core::shared::structure`).

use crate::core::shared::structure::Structure;
use std::fs;
use std::path::{Path, PathBuf};

mod check;
pub use check::{FIX_PROMPT, FORMAT, Issue, Report, check, folder_list, quick_fix};

/// The structure file of the repository at `root`.
pub fn path(root: &Path) -> PathBuf {
    root.join(Structure::FILE)
}

/// `None` when the repo has no structure file; `Err` with the reason when it does not parse.
pub fn load(root: &Path) -> Option<Result<Structure, String>> {
    let text = fs::read_to_string(root.join(Structure::FILE)).ok()?;
    Some(toml::from_str(&text).map_err(|e| e.to_string()))
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
