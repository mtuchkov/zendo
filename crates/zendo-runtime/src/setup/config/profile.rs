//! Agent profiles: Claude and Codex, and how to tell which one a command is.
use super::{PathBuf, Source, data_dir, quote};
pub use crate::core::shared::profile::{CLAUDE, CODEX, Kind, Names, Profile, kind_of};
use std::fs;

/// The folder of the adapter of `profile` in the data folder of zendo.
pub fn install_dir(profile: &Profile) -> PathBuf {
    data_dir().join(profile.dir)
}

pub fn entry_path(profile: &Profile) -> PathBuf {
    install_dir(profile)
        .join("node_modules")
        .join(profile.package)
        .join(profile.entry)
}

pub fn installed_version(profile: &Profile) -> Option<String> {
    let pkg = install_dir(profile)
        .join("node_modules")
        .join(profile.package)
        .join("package.json");
    let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(pkg).ok()?).ok()?;
    v["version"].as_str().map(str::to_string)
}

pub fn installed(profile: &Profile) -> bool {
    installed_version(profile).as_deref() == Some(profile.version) && entry_path(profile).exists()
}

/// The command of `profile`: the installed adapter, else npx.
pub fn command(profile: &Profile) -> (String, Source) {
    if entry_path(profile).exists() {
        (
            format!("node {}", quote(&entry_path(profile))),
            Source::Installed,
        )
    } else {
        (
            format!("npx -y {}@{}", profile.package, profile.version),
            Source::Npx,
        )
    }
}
