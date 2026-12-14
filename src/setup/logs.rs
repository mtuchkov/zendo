//! The file of the loglets of the documents, `.zendo/db.log.json` (UNDO-4, ADR 0014): the loglets
//! themselves are `text::loglets`.
use crate::text::loglets::Loglets;
use std::fs;
use std::path::Path;

pub const FILE: &str = "db.log.json";

/// The loglets of the repository; none when the file is not there or is broken (UNDO-11).
pub fn load(root: &Path) -> Loglets {
    fs::read_to_string(super::state::dir(root).join(FILE))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Write the file atomically: a temp file, then a rename.
pub fn save(logs: &Loglets, root: &Path) {
    let d = super::state::dir(root);
    if fs::create_dir_all(&d).is_err() {
        return;
    }
    super::state::ignore(&d);
    if let Ok(s) = serde_json::to_string(logs) {
        let tmp = d.join(format!("{FILE}.tmp"));
        if fs::write(&tmp, s).is_ok() {
            let _ = fs::rename(&tmp, d.join(FILE));
        }
    }
}

#[cfg(test)]
#[path = "logs_tests.rs"]
mod tests;
