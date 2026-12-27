//! The Codex home and the Codex config of the agents: paths, with no IO (CODEXCLI-6, CODEXCLI-9).
//! `setup::codex_trust` reads and writes the config.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The Codex home of the agents: `$CODEX_HOME` in `env`, else `.codex` in the folder `home`.
pub fn home(env: &BTreeMap<String, String>, home: &Path) -> PathBuf {
    env.get("CODEX_HOME")
        .filter(|v| !v.is_empty())
        .map_or_else(|| home.join(".codex"), PathBuf::from)
}

/// The Codex config of the agents: in `$CODEX_HOME` of `env`, else in the Codex home `process`
/// of zendo.
pub fn config_of(env: &BTreeMap<String, String>, process: PathBuf) -> PathBuf {
    env.get("CODEX_HOME")
        .filter(|v| !v.is_empty())
        .map_or(process, PathBuf::from)
        .join("config.toml")
}

#[cfg(test)]
#[path = "codex_home_tests.rs"]
mod tests;
