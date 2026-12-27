//! Visual evidence in tests: the snapshots of the screen scenarios (EVID-27, EVID-28).
#![allow(dead_code)]

pub mod boxes;
pub mod changes;
pub mod picture;
pub mod render;
pub mod snapshot;

use snapshot::Frame;
use std::path::{Path, PathBuf};
use std::{env, fs};

/// The folder of the snapshots in git: `tests/snapshots`.
pub fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots")
}

/// Compare the frames of `scenario` with its snapshot in git, or write the snapshot when
/// `ZENDO_UPDATE_SNAPSHOTS=1` asks for it (EVID-27, EVID-28). Fails the test on a difference.
pub fn check(scenario: &str, frames: &[Frame]) {
    if let Err(e) = check_in(&folder(), scenario, frames, updating()) {
        panic!("{e}");
    }
}

/// `ZENDO_UPDATE_SNAPSHOTS=1` asks to write the snapshots (EVID-28).
pub fn updating() -> bool {
    env::var("ZENDO_UPDATE_SNAPSHOTS").is_ok_and(|v| v == "1")
}

/// `check` on the snapshots of `dir`.
pub fn check_in(dir: &Path, scenario: &str, frames: &[Frame], update: bool) -> Result<(), String> {
    let path = dir.join(format!("{scenario}.frames"));
    let text = snapshot::text(frames);
    machine_free(&text).map_err(|e| format!("the scenario {scenario}: {e}"))?;
    let old = fs::read_to_string(&path).ok();
    if old.as_deref() == Some(text.as_str()) {
        return Ok(());
    }
    if update {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        return fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()));
    }
    let again = "if the change is meant, run the test again with ZENDO_UPDATE_SNAPSHOTS=1";
    Err(match old {
        None => format!(
            "the scenario {scenario} has no snapshot {}: {again}",
            path.display()
        ),
        Some(old) => format!(
            "the frames of the scenario {scenario} differ from {}{}: {again}",
            path.display(),
            first_difference(&old, &text)
        ),
    })
}

/// The first line that differs, for the message of a failed snapshot.
fn first_difference(old: &str, new: &str) -> String {
    let (mut a, mut b) = (old.lines(), new.lines());
    (1..)
        .find_map(|n| match (a.next(), b.next()) {
            (None, None) => Some(String::new()),
            (x, y) if x != y => Some(format!(
                " at line {n}:\n  snapshot: {}\n  frame:    {}",
                x.unwrap_or("(none)"),
                y.unwrap_or("(none)")
            )),
            _ => None,
        })
        .unwrap_or_default()
}

/// A snapshot holds only test data: no path of the temp folder, the home folder or the checkout,
/// and no user name as a part of a path (EVID-6). A path as `~/` is no sign: the help tells the
/// user to write `~/.zendo/keymap.toml`.
pub fn machine_free(text: &str) -> Result<(), String> {
    let temp = env::temp_dir()
        .to_string_lossy()
        .trim_end_matches('/')
        .to_string();
    let home = env::var("HOME").unwrap_or_default();
    let user = env::var("USER")
        .map(|u| format!("/{u}/"))
        .unwrap_or_default();
    [
        temp.as_str(),
        home.as_str(),
        user.as_str(),
        env!("CARGO_MANIFEST_DIR"),
    ]
    .into_iter()
    .filter(|s| s.len() > 1 && s.trim_matches('/').len() > 1)
    .find(|s| text.contains(s))
    .map_or(Ok(()), |s| {
        Err(format!("the snapshot holds `{s}` of the machine (EVID-6)"))
    })
}
