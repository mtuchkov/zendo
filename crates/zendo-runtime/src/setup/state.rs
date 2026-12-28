//! The state file `.zendo/db.json`: reading it and keeping it out of git. Its data is
//! `core::shared::state`.

pub use crate::core::shared::state::State;
use crate::text::zendo_dir::dir;
use std::path::{Path, PathBuf};
use std::{fs, io};

/// The files of `.zendo` that git does not see: the state, the loglets (UNDO-4), the log, and the
/// overrides of the user for the project (REPO-1, KEEP-3).
const IGNORED: &str = "db.json\ndb.json.tmp\ndb.log.json\ndb.log.json.tmp\nstate.json\nagent.log\npanic.log\noverrides.toml\n";

/// The file of the reports of the panics of zendo in the repository `root`: a file of zendo
/// itself, which each start keeps (FAIL-11).
pub fn panic_log(root: &Path) -> PathBuf {
    dir(root).join("panic.log")
}

/// Add `report` to the file `log` behind the reports that it holds (FAIL-11); the folder comes
/// when it is missing.
pub fn add_report(log: &Path, report: &str) -> io::Result<()> {
    use std::io::Write;
    log.parent().map_or(Ok(()), fs::create_dir_all)?;
    fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)?
        .write_all(report.as_bytes())
}

/// `.zendo/.gitignore` gets the files of IGNORED that it does not have; its other lines stay. The
/// error of the write, if it failed.
pub(crate) fn ignore(d: &Path) -> io::Result<()> {
    let path = d.join(".gitignore");
    let has = fs::read_to_string(&path).unwrap_or_default();
    let missing: String = IGNORED
        .lines()
        .filter(|f| !has.lines().any(|l| l == *f))
        .map(|f| format!("{f}\n"))
        .collect();
    if !missing.is_empty() {
        let sep = if has.is_empty() || has.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        return fs::write(&path, format!("{has}{sep}{missing}"));
    }
    Ok(())
}

/// The state of the repository at `root`; the state of a first start when no file of it reads.
pub fn load(root: &Path) -> State {
    let d = dir(root);
    // db.json replaced state.json in 0.3; read the old file once.
    fs::read_to_string(d.join("db.json"))
        .or_else(|_| fs::read_to_string(d.join("state.json")))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(State::unread)
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
