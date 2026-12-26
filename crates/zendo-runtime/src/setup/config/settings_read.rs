//! The reads of the settings files: the config, a profile file, the keymap (WRITE-17). A read
//! waits for a write of a second zendo that is halfway, but only briefly and once in a run for
//! each file: when the second zendo holds the lock longer, each later read of the file tries the
//! lock once, so that the start does not wait (A3R-20). A read that the lock stops gives the last
//! whole text of the file in this run, else its error, and the start names the file (A3R-23).
use crate::{atomic, keys};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::{io, mem};

/// The tries of the lock of the first read of a file, a pause of 20 ms between two: about 0.3 s.
const BRIEF: u32 = 15;

/// What the run knows of a file: a second zendo held its lock at the last read, the last whole
/// text, and the message of a read that the lock stopped.
#[derive(Default)]
struct Seen {
    held: bool,
    last: Option<Vec<u8>>,
    told: Option<String>,
    unread: bool,
    said: bool,
    blind: bool,
}

/// What the run knows of each file, by the folder of its locks and its path.
static RUN: Mutex<BTreeMap<(PathBuf, PathBuf), Seen>> = Mutex::new(BTreeMap::new());

fn run() -> MutexGuard<'static, BTreeMap<(PathBuf, PathBuf), Seen>> {
    RUN.lock().unwrap()
}

/// The bytes of the settings file `path`, read under its shared lock in `locks`.
pub(crate) fn read_settings(locks: &Path, path: &Path) -> io::Result<Vec<u8>> {
    read_settings_up_to(locks, path, u64::MAX)
}

/// As `read_settings`, with at most `most` bytes: a file that gives more fails with
/// `FileTooLarge`, whatever its size says (FAIL-1).
pub(crate) fn read_settings_up_to(locks: &Path, path: &Path, most: u64) -> io::Result<Vec<u8>> {
    let key = (locks.to_path_buf(), path.to_path_buf());
    let tries = if run().get(&key).is_some_and(|s| s.held) {
        1
    } else {
        BRIEF
    };
    let (read, held) = atomic::read_within_up_to(locks, path, tries, most);
    let mut run = run();
    let seen = run.entry(key).or_default();
    seen.held = held;
    seen.unread = held && read.is_err() && seen.last.is_none();
    match read {
        Ok(bytes) => {
            seen.last = Some(bytes.clone());
            Ok(bytes)
        }
        Err(error) if held => {
            let with = if seen.last.is_some() {
                "the text that it read before"
            } else {
                "the defaults"
            };
            seen.told = Some(format!(
                "cannot read {}: a second zendo holds its lock and writes it now, so this zendo runs with {with}: close the other zendo, then start again",
                path.display()
            ));
            seen.last.clone().ok_or(error)
        }
        Err(error) => Err(error),
    }
}

/// The refusal of a change that depends on the text of the settings file `path`, locked in `locks`,
/// when the last read
/// of this run gave no whole text, because a second zendo held its lock: the defaults stand in for
/// the file, and no change acts on them (FAIL-1, A3R-31, A3R-32).
pub(crate) fn refuse_unread(locks: &Path, path: &Path) -> Result<(), String> {
    match run()
        .get(&(locks.to_path_buf(), path.to_path_buf()))
        .is_some_and(|s| s.unread)
    {
        true => Err(format!(
            "cannot write {}: a second zendo holds its lock and writes it now, and this zendo could not read it: wait until it saves, or close it, then try again",
            path.display()
        )),
        false => Ok(()),
    }
}

/// The message of the settings file `path`, locked in `locks`, that a second zendo held while this
/// run read it, when no one said it yet: the trust question names the held config first (A3R-32).
pub(crate) fn tell_held(locks: &Path, path: &Path) -> Option<String> {
    let mut run = run();
    let seen = run
        .get_mut(&(locks.to_path_buf(), path.to_path_buf()))
        .filter(|s| !s.said)?;
    seen.said = seen.told.is_some();
    seen.told.clone()
}

/// The message of the settings file `path`, locked in `locks`, that a second zendo held while this
/// run read it, also when it was said: for an error that stops the run (A3R-42).
pub(crate) fn held_line(locks: &Path, path: &Path) -> Option<String> {
    let mut run = run();
    let seen = run.get_mut(&(locks.to_path_buf(), path.to_path_buf()))?;
    seen.said |= seen.told.is_some();
    seen.told.clone()
}

/// The messages of the held settings files that no one said yet, for the start; each is then said.
pub fn untold_notices() -> Vec<String> {
    run()
        .values_mut()
        .filter(|s| !s.said)
        .filter_map(|s| s.told.clone().inspect(|_| s.said = true))
        .collect()
}

/// The refusal of a change of the file `path` that was chosen without its text, while a second
/// zendo held it (A3R-40, A3R-52); the mark goes, and the next choice reads the file again. A
/// lock that the change meets is no refusal: the change waits for it, within the wait of the lock,
/// and edits the whole text that it reads under the lock (A3R-75).
pub(crate) fn refuse_blind(locks: &Path, path: &Path) -> Result<(), String> {
    match run()
        .get_mut(&(locks.to_path_buf(), path.to_path_buf()))
        .is_some_and(|s| mem::take(&mut s.blind))
    {
        true => Err(format!(
            "cannot write {}: a second zendo holds its lock or held it while zendo chose the file, so zendo could not read it: try again",
            path.display()
        )),
        false => Ok(()),
    }
}

/// The file `path`, locked in `locks`, was chosen for a change without its text, or with it
/// (`blind`): a change of a file chosen without its text is refused, also when the lock is free by
/// then, and the next choice reads the file again (PROFILE-23, A3R-52).
pub(crate) fn chosen(locks: &Path, path: &Path, blind: bool) {
    run()
        .entry((locks.to_path_buf(), path.to_path_buf()))
        .or_default()
        .blind = blind;
}

impl super::UserConfig {
    /// As `keymap`, with the keymap file read under its lock in `locks` (WRITE-17, A3R-72).
    pub fn keymap_in(&self, locks: &Path) -> (keys::Keymap, Vec<String>) {
        let (file, read_problem) = match self.keymap_file_in(locks) {
            Ok(f) => (f, None),
            Err(e) => (None, Some(e)),
        };
        let (map, mut problems) = keys::Keymap::new(file.as_ref(), &self.keys);
        problems.extend(read_problem);
        (map, problems)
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
