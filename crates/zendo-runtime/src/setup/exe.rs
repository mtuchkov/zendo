//! The path of the zendo program.
use std::env;
use std::path::{Path, PathBuf};

/// The path of this program. When an upgrade replaced the file while zendo runs, Linux names the
/// old file "<path> (deleted)"; the path is then the one of the new file.
pub fn exe() -> Option<PathBuf> {
    env::current_exe().ok().map(|p| live(&p))
}

/// `path`, or, when `path` does not exist, `path` without the mark " (deleted)".
pub fn live(path: &Path) -> PathBuf {
    if path.exists() {
        return path.to_path_buf();
    }
    let text = path.to_string_lossy();
    PathBuf::from(text.strip_suffix(" (deleted)").unwrap_or(&text))
}

#[cfg(test)]
#[path = "exe_tests.rs"]
mod tests;
