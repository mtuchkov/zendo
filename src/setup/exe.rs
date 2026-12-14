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

/// This program is a development build: install-dev.sh built it with the mark
/// `ZENDO_DEV_BUILD=1` (CMD-29).
pub fn dev_build() -> bool {
    option_env!("ZENDO_DEV_BUILD") == Some("1")
}

/// This program is a release build: the release workflow built it with the mark
/// `ZENDO_RELEASE=1`, which build.rs passes on (CMD-34, CMD-35).
pub fn release_build() -> bool {
    option_env!("ZENDO_RELEASE") == Some("1")
}

/// Where this program comes from, for its upgrade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    /// Built by cargo from a clone or from GitHub: `zendo upgrade` builds the newest zendo (CMD-8).
    Git,
    /// A development build of install-dev.sh: it does not upgrade (CMD-29).
    Dev,
    /// A release build of the release workflow: install.sh upgrades it (CMD-35).
    Release,
}

/// Where this program comes from: the mark of install-dev.sh first, then the mark of a release.
pub fn build() -> Build {
    match (dev_build(), release_build()) {
        (true, _) => Build::Dev,
        (false, true) => Build::Release,
        (false, false) => Build::Git,
    }
}

#[cfg(test)]
#[path = "exe_tests.rs"]
mod tests;
