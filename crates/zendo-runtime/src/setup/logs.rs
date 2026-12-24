//! The file of the loglets of the documents, `.zendo/db.log.json` (UNDO-4, ADR 0014): the loglets
//! themselves are `text::loglets`. The runtime writes the file with the other files of zendo
//! itself (`runtime::platform::perform`).
use crate::text::loglets::Loglets;
use crate::text::zendo_dir;
use std::fs;
use std::path::Path;

pub const FILE: &str = "db.log.json";

/// The loglets of the repository; none when the file is not there or is broken (UNDO-11).
pub fn load(root: &Path) -> Loglets {
    fs::read_to_string(zendo_dir::dir(root).join(FILE))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "logs_tests.rs"]
mod tests;
