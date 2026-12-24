//! The version of zendo: the commit that the program was built from, the clone that it came from,
//! the version line of `zendo --version` and of the help, and the marks of a development and of a
//! release build. These are build values of the root, which only the root reads (ADR 0049).

use super::{Path, PathBuf};
use crate::repo;
use std::{env, fs};

/// The commit this binary was built from: put in by build.rs, else the one
/// `cargo install --git` recorded.
pub fn installed_commit() -> Option<String> {
    if let Some(c) = option_env!("ZENDO_COMMIT") {
        return Some(c.to_string());
    }
    recorded_commit()
}

pub(super) fn built_dirty() -> bool {
    option_env!("ZENDO_DIRTY") == Some("1")
}

/// A folder is the zendo repository: a git work tree with the zendo package and its mock agent.
pub fn is_zendo_repo(dir: &Path) -> bool {
    let cargo = fs::read_to_string(dir.join("Cargo.toml")).unwrap_or_default();
    repo::is_repo(dir)
        && cargo.lines().any(|l| l.trim() == "name = \"zendo\"")
        && (dir.join("src/bin/zendo-mock-agent/main.rs").exists()
            || dir.join("src/bin/zendo-mock-agent.rs").exists())
}

/// The clone this binary was built from, when it was built from your own copy
/// (not from cargo's checkout of GitHub) and the copy is still there.
pub fn local_clone() -> Option<PathBuf> {
    let src = PathBuf::from(option_env!("ZENDO_SRC")?);
    let from_cargo = src.components().any(|c| c.as_os_str() == "checkouts")
        && src.to_string_lossy().contains(".cargo");
    (!from_cargo && is_zendo_repo(&src)).then_some(src)
}

pub(super) fn recorded_commit() -> Option<String> {
    let home = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".cargo")))?;
    let roots = [
        env::var_os("CARGO_INSTALL_ROOT").map(PathBuf::from),
        Some(home),
    ];
    for root in roots.into_iter().flatten() {
        let Ok(text) = fs::read_to_string(root.join(".crates2.json")) else {
            continue;
        };
        let Ok(j) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        for key in j["installs"].as_object().into_iter().flat_map(|m| m.keys()) {
            if let Some(src) = key.strip_prefix("zendo ")
                && let Some(sha) = src.rsplit('#').next().filter(|_| src.contains("#"))
            {
                return Some(sha.trim_end_matches(')').to_string());
            }
        }
    }
    None
}

/// `zendo --version`: the version, the commit, uncommitted changes, and the local copy it came from.
pub fn version_line() -> String {
    version_line_in(&env::var("HOME").unwrap_or_default())
}

/// The version line for the home folder `home`, which shows as `~`.
pub(super) fn version_line_in(home: &str) -> String {
    let Some(c) = installed_commit() else {
        return format!("zendo {}", env!("CARGO_PKG_VERSION"));
    };
    let mut parts = vec![c[..7.min(c.len())].to_string()];
    if built_dirty() {
        parts[0].push_str("+changes");
    }
    if let Some(src) = local_clone() {
        let shown = src.display().to_string();
        let shown = match shown.strip_prefix(home).filter(|_| !home.is_empty()) {
            Some(rest) => format!("~{rest}"),
            None => shown,
        };
        parts.push(format!("local: {shown}"));
    }
    format!("zendo {} ({})", env!("CARGO_PKG_VERSION"), parts.join(", "))
}

/// The version for the help: only the version, and the details of `version_line` only for a build
/// with uncommitted changes (PANES-31).
pub fn help_version() -> String {
    help_version_for(built_dirty(), &env::var("HOME").unwrap_or_default())
}

pub(super) fn help_version_for(dirty: bool, home: &str) -> String {
    if dirty {
        version_line_in(home)
    } else {
        format!("zendo {}", env!("CARGO_PKG_VERSION"))
    }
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
