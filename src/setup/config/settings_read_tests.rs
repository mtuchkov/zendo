use super::{BRIEF, held_notices};
use crate::atomic;
use std::fs;
use std::path::PathBuf;
use zendo_test_support::test_folder;

/// A clean folder of the test `name` with a config file `text`, and its lock folder.
fn config_with(name: &str, text: &str) -> (PathBuf, PathBuf) {
    let dir = test_folder::temp(&format!("zendo-settings-read-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("config.toml"), text).unwrap();
    (dir.join("locks"), dir.join("config.toml"))
}

// WRITE-17, A3R-20: a second zendo holds the lock of the config for long, and the start reads the
// config many times: only the first read waits, and briefly; the start is not delayed by each.
#[test]
fn a_held_lock_delays_the_reads_of_a_file_once_and_briefly() {
    let (locks, path) = config_with("brief", "width = 80\n");
    let held = atomic::lock(&locks, &path).unwrap();
    let before = atomic::pauses();
    let widths: Vec<Option<u16>> = (0..6)
        .map(|_| super::super::UserConfig::read_in(&locks, &path).0.width)
        .collect();
    let paused = atomic::pauses() - before;
    drop(held);
    assert!(
        widths.iter().all(|w| *w == Some(80)),
        "a whole file with no backup reads: {widths:?}"
    );
    // The pauses of the brief wait of the first read, and none for the next reads: 14 pauses of
    // 20 ms, well under a second.
    assert_eq!(paused, BRIEF - 1, "six reads paused {paused} times");
    assert_eq!(paused, 14, "the brief wait is 15 tries");
}

// FAIL-1, FAIL-6, A3R-23: a second zendo stopped halfway through a write of the config and keeps
// its lock and its backup. A read gives the last whole text of the run; with none, the defaults.
// Either way the start names the file and the second zendo, with the step.
#[test]
fn a_long_hold_runs_with_the_last_whole_text_and_says_so() {
    let (locks, path) = config_with("long-hold", "width = 80\n");
    assert_eq!(
        super::super::UserConfig::read_in(&locks, &path).0.width,
        Some(80)
    );
    let (other_locks, other) = config_with("long-hold-first", "width = 90\n");
    let holds = [(&locks, &path), (&other_locks, &other)].map(|(l, p)| {
        let held = atomic::lock(l, p).unwrap();
        fs::write(p.with_file_name("config.toml~~"), "width = 70\n").unwrap();
        fs::write(p, "wid").unwrap();
        held
    });
    let (last, first) = (
        super::super::UserConfig::read_in(&locks, &path),
        super::super::UserConfig::read_in(&other_locks, &other),
    );
    drop(holds);
    assert_eq!(last.0.width, Some(80), "the last whole text of the run");
    assert_eq!(first.0.width, None, "no whole text was read: the defaults");
    let told = held_notices();
    for (file, with) in [
        (&path, "the text that it read before"),
        (&other, "the defaults"),
    ] {
        let line = told
            .iter()
            .find(|t| t.contains(&file.display().to_string()))
            .unwrap_or_else(|| panic!("{file:?} is named: {told:#?}"));
        assert!(
            line.contains("a second zendo holds its lock")
                && line.contains(with)
                && line.contains("close the other zendo, then start again"),
            "{line}"
        );
    }
}

// WRITE-17, A3R-21: the screen reads its settings through `layers::load`: the config and the
// profile file of the run each wait for a write of a second zendo that is halfway.
#[test]
fn the_layers_wait_for_a_write_halfway() {
    let (locks, path) = config_with("layers", "width = 70\n");
    let profile = super::super::layers::profile_file(&path, "work");
    fs::create_dir_all(profile.parent().unwrap()).unwrap();
    fs::write(&profile, "music = true\n").unwrap();
    let theirs: &[u8] = b"width = 80\nagent = \"codex\"\n";
    let run = atomic::meet_halfway(&locks, &path, Some(b"# mine\nwid"), theirs, || {
        super::super::layers::load_in(
            &locks,
            &path,
            &super::super::layers::Sources::of_profile(Some("work")),
        )
    });
    assert_eq!(
        (run.cfg.width, run.cfg.agent.as_deref(), run.cfg.music),
        (Some(80), Some("codex"), Some(true))
    );
    let run = atomic::meet_halfway(&locks, &profile, Some(b"mus"), b"music = false\n", || {
        super::super::layers::load_in(
            &locks,
            &path,
            &super::super::layers::Sources::of_profile(Some("work")),
        )
    });
    assert_eq!((run.cfg.width, run.cfg.music), (Some(80), Some(false)));
}

// WRITE-17, A3R-21: the keymap file waits for a write of a second zendo that is halfway.
#[test]
fn the_keymap_waits_for_a_write_halfway() {
    let (locks, path) = config_with("keymap", "");
    let keymap = path.with_file_name("keys.toml");
    fs::write(&keymap, "").unwrap();
    let cfg = super::super::UserConfig {
        keymap: Some(keymap.display().to_string()),
        ..Default::default()
    };
    let read = atomic::meet_halfway(
        &locks,
        &keymap,
        Some(b"[read]\nthe"),
        b"[read]\ntheme = \"T\"\n",
        || cfg.keymap_file_in(&locks),
    );
    assert!(
        read.as_ref().is_ok_and(Option::is_some),
        "the whole keymap reads: {read:?}"
    );
}
