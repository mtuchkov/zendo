//! The reads of the settings files: the config, a profile file, the keymap (WRITE-17). A read
//! waits for a write of a second zendo that is halfway, but only briefly and once in a run for
//! each file: when the second zendo holds the lock longer, each later read of the file tries the
//! lock once, so that the start does not wait (A3R-20). A read that the lock stops gives the last
//! whole text of the file in this run, else its error, and the start names the file (A3R-23).
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// The tries of the lock of the first read of a file, a pause of 20 ms between two: about 0.3 s.
const BRIEF: u32 = 15;

/// What the run knows of a file: a second zendo held its lock at the last read, the last whole
/// text, and the message of a read that the lock stopped.
#[derive(Default)]
struct Seen {
    held: bool,
    last: Option<Vec<u8>>,
    told: Option<String>,
}

static RUN: Mutex<BTreeMap<PathBuf, Seen>> = Mutex::new(BTreeMap::new());

fn run() -> std::sync::MutexGuard<'static, BTreeMap<PathBuf, Seen>> {
    RUN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The bytes of the settings file `path`, read under its shared lock in `locks`.
pub(crate) fn read_settings(locks: &Path, path: &Path) -> io::Result<Vec<u8>> {
    let tries = if run().get(path).is_some_and(|s| s.held) { 1 } else { BRIEF };
    let (read, held) = crate::atomic::read_within(locks, path, tries);
    let mut run = run();
    let seen = run.entry(path.to_path_buf()).or_default();
    seen.held = held;
    match read {
        Ok(bytes) => {
            seen.last = Some(bytes.clone());
            Ok(bytes)
        }
        Err(error) if held => {
            let with = if seen.last.is_some() { "the text that it read before" } else { "the defaults" };
            seen.told = Some(format!("cannot read {}: a second zendo holds its lock and writes it now, so this zendo runs with {with}: close the other zendo, then start again", path.display()));
            seen.last.clone().ok_or(error)
        }
        Err(error) => Err(error),
    }
}

/// The messages of the settings files that a second zendo held while this run read them, for
/// the start (FAIL-6, A3R-23).
pub fn held_notices() -> Vec<String> {
    run().values().filter_map(|s| s.told.clone()).collect()
}

#[cfg(test)]
#[path = "settings_read_tests.rs"]
mod tests;
