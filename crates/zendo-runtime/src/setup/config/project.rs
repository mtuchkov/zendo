//! The overrides of the user for one project: `.zendo/overrides.toml` of the main checkout, the
//! last layer of a run (REPO-1). Git does not see it (`setup::state`), and it holds only the
//! settings of zendo itself; the answer project of the question at the quit writes it (KEEP-3), and
//! the answer profile takes the line of a setting out of it (KEEP-4).
use super::UserConfig;
use super::layers::Sources;
use super::read::read_raw;
use crate::text::zendo_dir;
use std::path::{Path, PathBuf};
use toml::de;

/// The name of the file in `.zendo/`.
pub const NAME: &str = "overrides.toml";

/// The file of the project of the main checkout `root`.
pub fn project_file(root: &Path) -> PathBuf {
    zendo_dir::dir(root).join(NAME)
}

/// The file of the project of the run of `sources`: none outside a main checkout.
pub fn of_sources(sources: &Sources) -> Option<PathBuf> {
    sources.repo.as_ref().map(|r| project_file(&r.root))
}

/// Take the line of the setting `key` out of the file `path` under its lock in `locks`, when the
/// file sets it; every other line stays, and a file that does not set it is not written (KEEP-4,
/// CMD-19).
pub fn drop_key(locks: &Path, path: &Path, key: &str) -> Result<(), String> {
    super::change::change_file(locks, path, |bytes| {
        let Some(bytes) = bytes else {
            return Ok(None);
        };
        if !read_raw(&String::from_utf8_lossy(bytes))
            .all
            .contains_key(key)
        {
            return Ok(None);
        }
        let before = UserConfig::of_bytes(Some(bytes));
        let mut table = toml::Table::try_from(&before).map_err(|e| e.to_string())?;
        table.remove(key);
        let after: UserConfig = toml::Value::Table(table)
            .try_into()
            .map_err(|e: de::Error| e.to_string())?;
        after.edited(Some(bytes), &before).map(Some)
    })
}
