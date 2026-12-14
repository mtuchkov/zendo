use super::{CLAUDE, CODEX, Kind, UserConfig};
use crate::setup::config::paths::json_config_to_toml;

// CODEXCLI-1, CODEXCLI-2: the profile builds the command line of the hand-off; only Claude Code
// gets the options of Claude Code.
#[test]
fn the_profile_builds_the_command_line_of_the_handoff() {
    let codex = CODEX.handoff_command().expect("Codex has a hand-off");
    assert_eq!((codex.program.as_str(), codex.args, codex.claude), ("codex", vec!["resume".to_string()], false));
    let claude = CLAUDE.handoff_command().expect("Claude has a hand-off");
    assert_eq!((claude.program.as_str(), claude.args, claude.claude), ("claude", vec!["--resume".to_string()], true));
}

// CODEXCLI-4: each profile names its agent and its command-line tool, and the names fill the
// marks `{agent}` and `{cli}` of a text of the UI.
#[test]
fn the_profile_names_the_agent_in_the_ui() {
    let (claude, codex) = (CLAUDE.names(), CODEX.names());
    assert_eq!((claude.agent.as_str(), claude.cli.as_str()), ("Claude", "Claude Code"));
    assert_eq!((codex.agent.as_str(), codex.cli.as_str()), ("Codex", "Codex"));
    assert_eq!(codex.fill("ask {agent}; open in {cli}"), "ask Codex; open in Codex");
    assert_eq!(claude.fill("ask {agent}; open in {cli}"), "ask Claude; open in Claude Code");
}

// The JSON config of before 0.11.1 becomes the TOML config once.
#[test]
fn the_json_config_becomes_toml_once() {
    let base = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-move-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&base);
    let (legacy, config) = (base.join(".config/zendo"), base.join(".zendo/config.toml"));
    std::fs::create_dir_all(&legacy).unwrap();
    std::fs::write(legacy.join("config.json"), "{\"agent\": \"node /x/agent/index.js\"}").unwrap();
    // The folders are arguments: a test must not change `HOME` of the process, which the tests share.
    assert_eq!(json_config_to_toml(&base.join("locks"), &legacy, &config), Some((legacy.join("config.json"), config.clone())));
    assert!(!legacy.exists(), "the JSON config became TOML, and its folder is gone");
    assert!(std::fs::read_to_string(&config).unwrap().contains("node /x/agent/index.js"));
    assert_eq!(json_config_to_toml(&base.join("locks"), &legacy, &config), None, "the config moves only once");
    let _ = std::fs::remove_dir_all(&base);
}

// ATTN-8, ATTN-9: `sound` in the config, and a config file in another place.
#[test]
fn sound_goes_into_the_config_and_back() {
    let c: UserConfig = toml::from_str("sound = false").unwrap();
    assert_eq!(c.sound, Some(false));
    assert_eq!(UserConfig::default().sound, None, "no setting: the default");
    let path = crate::runtime::test_folder::temp("zendo-sound").join("config.toml");
    let c = UserConfig { sound: Some(true), ..Default::default() };
    c.save_to(&path.with_file_name("locks"), &path).unwrap();
    assert!(std::fs::read_to_string(&path).unwrap().contains("sound = true"));
    assert_eq!(UserConfig::load_from(&path).sound, Some(true));
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

// NAMES-12, NAMES-13: the model that names the agent sessions: `haiku` for Claude and `luna` for
// Codex by default, the one of `[name_models]` in the config, none for another agent or when the
// config sets an empty name.
#[test]
fn the_name_model_comes_from_the_config_with_defaults() {
    let none = UserConfig::default();
    assert_eq!(none.name_model(Kind::Claude).as_deref(), Some("haiku"));
    assert_eq!(none.name_model(Kind::Codex).as_deref(), Some("luna"));
    assert_eq!(none.name_model(Kind::Other), None);
    let set: UserConfig = toml::from_str("[name_models]\nclaude = \"sonnet\"\ncodex = \"\"\nother = \"small\"\n").unwrap();
    assert_eq!(set.name_model(Kind::Claude).as_deref(), Some("sonnet"));
    assert_eq!(set.name_model(Kind::Codex), None);
    assert_eq!(set.name_model(Kind::Other).as_deref(), Some("small"));
}

// FAIL-2, CMD-19: a config that is a link into a dotfiles repository stays a link when zendo saves a
// setting; the file that the link names gets only the changed line.
#[cfg(unix)]
#[test]
fn a_saved_setting_keeps_a_linked_config_a_link() {
    let base = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-config-link-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("dotfiles")).unwrap();
    std::fs::write(base.join("dotfiles/config.toml"), "# my settings\nsound = true\n").unwrap();
    std::os::unix::fs::symlink(base.join("dotfiles/config.toml"), base.join("config.toml")).unwrap();
    let path = base.join("config.toml");
    let before = UserConfig::load_from(&path);
    let mut after = UserConfig::load_from(&path);
    after.sound = Some(false);
    after.save_changes(&base.join("locks"), &path, &before).unwrap();
    assert!(std::fs::symlink_metadata(&path).unwrap().file_type().is_symlink(), "the link stays");
    assert_eq!(std::fs::read_to_string(base.join("dotfiles/config.toml")).unwrap(), "# my settings\nsound = false\n");
    let _ = std::fs::remove_dir_all(&base);
}

// TELEM-12: `stats = false` turns off the telemetry log; the old name `usage = false` works the
// same, and `stats` wins when both are there.
#[test]
fn stats_false_turns_the_stats_off() {
    let stats = |text: &str| toml::from_str::<UserConfig>(text).unwrap().stats();
    assert!(stats(""), "on by default");
    assert!(!stats("stats = false"));
    assert!(!stats("usage = false"), "the old name");
    assert!(stats("stats = true\nusage = false"), "the new name wins");
}

// ADR 0029, WRITE-5, WRITE-8, WRITE-17, WRITE-26, FAIL-2: a saved setting goes in place into the
// config, which keeps its identity: a second hard link sees the change. The write waits for the
// lock of a second zendo and fails after its tries, and a backup `config.toml~~` that waits stops
// it; the file keeps its content each time.
#[cfg(unix)]
#[test]
fn a_saved_setting_goes_in_place_under_the_lock() {
    use std::os::unix::fs::MetadataExt;
    let base = crate::runtime::test_folder::temp("zendo-config-in-place");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let (path, link, locks) = (base.join("config.toml"), base.join("second.toml"), base.join("locks"));
    std::fs::write(&path, "# mine\nsound = true\n").unwrap();
    std::fs::hard_link(&path, &link).unwrap();
    let inode = std::fs::metadata(&path).unwrap().ino();
    UserConfig::update(&locks, &path, |u| u.sound = Some(false)).unwrap();
    assert_eq!(std::fs::read_to_string(&link).unwrap(), "# mine\nsound = false\n", "the second link sees the change");
    assert_eq!(std::fs::metadata(&path).unwrap().ino(), inode, "the same file");
    assert!(!crate::atomic::backup_of(&path).exists(), "the backup went after the write");
    let held = crate::atomic::lock(&locks, &path).unwrap();
    let err = UserConfig::update(&locks, &path, |u| u.sound = Some(true)).expect_err("a second zendo holds the lock");
    assert!(err.contains("config.toml"), "{err}");
    drop(held);
    std::fs::write(crate::atomic::backup_of(&path), "# mine\nsound = true\n").unwrap();
    assert!(UserConfig::update(&locks, &path, |u| u.sound = Some(true)).is_err(), "a backup that waits stops the write");
    assert!(UserConfig { sound: Some(true), ..Default::default() }.save_to(&locks, &path).is_err(), "also of the whole file");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "# mine\nsound = false\n");
    let _ = std::fs::remove_dir_all(&base);
}

/// A clean folder of the test `name` with a config file `text`, and its lock folder.
fn config_with(name: &str, text: &str) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = crate::runtime::test_folder::temp(&format!("zendo-config-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("config.toml"), text).unwrap();
    (dir.join("locks"), dir.join("config.toml"))
}

// CMD-19, WRITE-17, FAIL-3, A3R-1: a save of a setting while a second zendo writes the config in
// place, halfway: the save waits and edits the whole text, so that no other setting is lost.
#[test]
fn a_save_keeps_the_settings_of_a_config_written_halfway() {
    let (locks, path) = config_with("halfway", "# mine\nwidth = 80\nagent = \"my agent\"\nsound = true\n");
    let theirs = b"# mine\nwidth = 80\nagent = \"my agent\"\nsound = false\n";
    let saved = crate::atomic::meet_halfway(&locks, &path, Some(b"# mine\n"), theirs, || UserConfig::update(&locks, &path, |u| u.music = Some(false)));
    assert_eq!(saved, Ok(()));
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text, "# mine\nwidth = 80\nagent = \"my agent\"\nsound = false\nmusic = false\n");
}

// CMD-19, WRITE-17, A3R-1, A3R-75: two saves of the config at one time: both settings stay. The
// save that comes while the other writes is not refused for the lock that it meets, however long
// the other holds it within the wait: it waits for the lock and changes the whole new text. The
// order comes from signals: the other save ends its write when this save has started.
#[test]
fn two_saves_of_the_config_at_one_time_keep_both() {
    let (locks, path) = config_with("both", "# mine\nsound = true\n");
    let held = crate::atomic::lock(&locks, &path).unwrap();
    std::fs::write(path.with_file_name("config.toml~~"), "# mine\nsound = true\n").unwrap();
    std::fs::write(&path, "# mine\nsou").unwrap();
    assert_eq!(super::settings_read::refuse_blind(&locks, &path), Ok(()), "a lock that the save meets is no refusal");
    let (started, go) = std::sync::mpsc::channel();
    let saved = std::thread::scope(|s| {
        let path = &path;
        s.spawn(move || {
            go.recv().unwrap();
            std::fs::write(path, "# mine\nsound = false\n").unwrap();
            std::fs::remove_file(path.with_file_name("config.toml~~")).unwrap();
            drop(held);
        });
        started.send(()).unwrap();
        UserConfig::update(&locks, path, |u| u.music = Some(false))
    });
    assert_eq!(saved, Ok(()));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "# mine\nsound = false\nmusic = false\n");
}
