use super::{CLAUDE, CODEX, Kind, UserConfig, apply_setting, settings_of};
use crate::atomic;
use crate::core::shared::setting::Setting;
use crate::keys::Pane;
use crate::setup::config::paths::json_config_to_toml;
#[cfg(unix)]
use std::os::unix::fs as unix_fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::{env, fs as std_fs, thread};
use zendo_test_support::test_folder;

// CODEXCLI-4: each profile names its agent and its command-line tool, and the names fill the
// marks `{agent}` and `{cli}` of a text of the UI.
#[test]
fn the_profile_names_the_agent_in_the_ui() {
    let (claude, codex) = (CLAUDE.names(), CODEX.names());
    assert_eq!(
        (claude.agent.as_str(), claude.cli.as_str()),
        ("Claude", "Claude Code")
    );
    assert_eq!(
        (codex.agent.as_str(), codex.cli.as_str()),
        ("Codex", "Codex")
    );
    assert_eq!(
        codex.fill("ask {agent}; open in {cli}"),
        "ask Codex; open in Codex"
    );
    assert_eq!(
        claude.fill("ask {agent}; open in {cli}"),
        "ask Claude; open in Claude Code"
    );
}

// The JSON config of before 0.11.1 becomes the TOML config once.
#[test]
fn the_json_config_becomes_toml_once() {
    let base = test_folder::own(env::temp_dir().join(format!("zendo-move-{}", test_folder::tag())));
    let _ = std_fs::remove_dir_all(&base);
    let (legacy, config) = (base.join(".config/zendo"), base.join(".zendo/config.toml"));
    std_fs::create_dir_all(&legacy).unwrap();
    std_fs::write(
        legacy.join("config.json"),
        "{\"agent\": \"node /x/agent/index.js\"}",
    )
    .unwrap();
    // The folders are arguments: a test must not change `HOME` of the process, which the tests share.
    assert_eq!(
        json_config_to_toml(&base.join("locks"), &legacy, &config),
        Some((legacy.join("config.json"), config.clone()))
    );
    assert!(
        !legacy.exists(),
        "the JSON config became TOML, and its folder is gone"
    );
    assert!(
        std_fs::read_to_string(&config)
            .unwrap()
            .contains("node /x/agent/index.js")
    );
    assert_eq!(
        json_config_to_toml(&base.join("locks"), &legacy, &config),
        None,
        "the config moves only once"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// ATTN-8, ATTN-9: `sound` in the config, and a config file in another place.
#[test]
fn sound_goes_into_the_config_and_back() {
    let c: UserConfig = toml::from_str("sound = false").unwrap();
    assert_eq!(c.sound, Some(false));
    assert_eq!(UserConfig::default().sound, None, "no setting: the default");
    let path = test_folder::temp("zendo-sound").join("config.toml");
    let c = UserConfig {
        sound: Some(true),
        ..Default::default()
    };
    c.save_to(&path.with_file_name("locks"), &path).unwrap();
    assert!(
        std_fs::read_to_string(&path)
            .unwrap()
            .contains("sound = true")
    );
    assert_eq!(UserConfig::load_from(&path).sound, Some(true));
    let _ = std_fs::remove_dir_all(path.parent().unwrap());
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
    let set: UserConfig =
        toml::from_str("[name_models]\nclaude = \"sonnet\"\ncodex = \"\"\nother = \"small\"\n")
            .unwrap();
    assert_eq!(set.name_model(Kind::Claude).as_deref(), Some("sonnet"));
    assert_eq!(set.name_model(Kind::Codex), None);
    assert_eq!(set.name_model(Kind::Other).as_deref(), Some("small"));
}

// FAIL-2, CMD-19: a config that is a link into a dotfiles repository stays a link when zendo saves a
// setting; the file that the link names gets only the changed line.
#[cfg(unix)]
#[test]
fn a_saved_setting_keeps_a_linked_config_a_link() {
    let base =
        test_folder::own(env::temp_dir().join(format!("zendo-config-link-{}", test_folder::tag())));
    let _ = std_fs::remove_dir_all(&base);
    std_fs::create_dir_all(base.join("dotfiles")).unwrap();
    std_fs::write(
        base.join("dotfiles/config.toml"),
        "# my settings\nsound = true\n",
    )
    .unwrap();
    unix_fs::symlink(base.join("dotfiles/config.toml"), base.join("config.toml")).unwrap();
    let path = base.join("config.toml");
    let before = UserConfig::load_from(&path);
    let mut after = UserConfig::load_from(&path);
    after.sound = Some(false);
    after
        .save_changes(&base.join("locks"), &path, &before)
        .unwrap();
    assert!(
        std_fs::symlink_metadata(&path)
            .unwrap()
            .file_type()
            .is_symlink(),
        "the link stays"
    );
    assert_eq!(
        std_fs::read_to_string(base.join("dotfiles/config.toml")).unwrap(),
        "# my settings\nsound = false\n"
    );
    let _ = std_fs::remove_dir_all(&base);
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
    let base = test_folder::temp("zendo-config-in-place");
    let _ = std_fs::remove_dir_all(&base);
    std_fs::create_dir_all(&base).unwrap();
    let (path, link, locks) = (
        base.join("config.toml"),
        base.join("second.toml"),
        base.join("locks"),
    );
    std_fs::write(&path, "# mine\nsound = true\n").unwrap();
    std_fs::hard_link(&path, &link).unwrap();
    let inode = std_fs::metadata(&path).unwrap().ino();
    UserConfig::update(&locks, &path, |u| u.sound = Some(false)).unwrap();
    assert_eq!(
        std_fs::read_to_string(&link).unwrap(),
        "# mine\nsound = false\n",
        "the second link sees the change"
    );
    assert_eq!(
        std_fs::metadata(&path).unwrap().ino(),
        inode,
        "the same file"
    );
    assert!(
        !atomic::backup_of(&path).exists(),
        "the backup went after the write"
    );
    let held = atomic::lock(&locks, &path).unwrap();
    let err = UserConfig::update(&locks, &path, |u| u.sound = Some(true))
        .expect_err("a second zendo holds the lock");
    assert!(err.contains("config.toml"), "{err}");
    drop(held);
    std_fs::write(atomic::backup_of(&path), "# mine\nsound = true\n").unwrap();
    assert!(
        UserConfig::update(&locks, &path, |u| u.sound = Some(true)).is_err(),
        "a backup that waits stops the write"
    );
    assert!(
        UserConfig {
            sound: Some(true),
            ..Default::default()
        }
        .save_to(&locks, &path)
        .is_err(),
        "also of the whole file"
    );
    assert_eq!(
        std_fs::read_to_string(&path).unwrap(),
        "# mine\nsound = false\n"
    );
    let _ = std_fs::remove_dir_all(&base);
}

/// A clean folder of the test `name` with a config file `text`, and its lock folder.
fn config_with(name: &str, text: &str) -> (PathBuf, PathBuf) {
    let dir = test_folder::temp(&format!("zendo-config-{name}"));
    let _ = std_fs::remove_dir_all(&dir);
    std_fs::create_dir_all(&dir).unwrap();
    std_fs::write(dir.join("config.toml"), text).unwrap();
    (dir.join("locks"), dir.join("config.toml"))
}

// CMD-19, WRITE-17, FAIL-3, A3R-1: a save of a setting while a second zendo writes the config in
// place, halfway: the save waits and edits the whole text, so that no other setting is lost.
#[test]
fn a_save_keeps_the_settings_of_a_config_written_halfway() {
    let (locks, path) = config_with(
        "halfway",
        "# mine\nwidth = 80\nagent = \"my agent\"\nsound = true\n",
    );
    let theirs = b"# mine\nwidth = 80\nagent = \"my agent\"\nsound = false\n";
    let saved = atomic::meet_halfway(&locks, &path, Some(b"# mine\n"), theirs, || {
        UserConfig::update(&locks, &path, |u| u.music = Some(false))
    });
    assert_eq!(saved, Ok(()));
    let text = std_fs::read_to_string(&path).unwrap();
    assert_eq!(
        text,
        "# mine\nwidth = 80\nagent = \"my agent\"\nsound = false\nmusic = false\n"
    );
}

// CMD-19, WRITE-17, A3R-1, A3R-75: two saves of the config at one time: both settings stay. The
// save that comes while the other writes is not refused for the lock that it meets: it waits for
// the lock and changes the whole new text. The order comes from signals, not from the time of the
// tries of the lock: the first pause of this save between two tries tells the other save to end
// its write, and waits until it let the lock go.
#[test]
fn two_saves_of_the_config_at_one_time_keep_both() {
    let (locks, path) = config_with("both", "# mine\nsound = true\n");
    let held = atomic::lock(&locks, &path).unwrap();
    std_fs::write(
        path.with_file_name("config.toml~~"),
        "# mine\nsound = true\n",
    )
    .unwrap();
    std_fs::write(&path, "# mine\nsou").unwrap();
    assert_eq!(
        super::settings_read::refuse_blind(&locks, &path),
        Ok(()),
        "a lock that the save meets is no refusal"
    );
    let ((met, meets), (free, freed)) = (mpsc::channel::<()>(), mpsc::channel::<()>());
    let saved = thread::scope(|s| {
        let path = &path;
        s.spawn(move || {
            // A save that ends with no pause drops `met`: the wait ends then too.
            let _ = meets.recv();
            std_fs::write(path, "# mine\nsound = false\n").unwrap();
            std_fs::remove_file(path.with_file_name("config.toml~~")).unwrap();
            drop(held);
            drop(free);
        });
        atomic::on_first_pause(move || {
            let _ = met.send(());
            let _ = freed.recv();
        });
        let saved = UserConfig::update(&locks, path, |u| u.music = Some(false));
        // A hook that no pause took drops its sender here, so the other save does not wait.
        atomic::on_first_pause(|| {});
        saved
    });
    assert_eq!(saved, Ok(()));
    assert_eq!(
        std_fs::read_to_string(&path).unwrap(),
        "# mine\nsound = false\nmusic = false\n"
    );
}

// SYNTAX-4, CMD-19: a setting of a button changes only its own key, and a decline twice lands once.
#[test]
fn a_setting_of_a_button_changes_only_its_key() {
    let mut user = UserConfig {
        music: Some(false),
        ..Default::default()
    };
    let declined = Setting::Declined(vec!["proto".into(), "tf".into()]);
    apply_setting(&declined, &mut user);
    apply_setting(&declined, &mut user);
    assert_eq!(
        user.highlight.as_ref().and_then(|h| h.declined.clone()),
        Some(vec!["proto".to_string(), "tf".to_string()]),
        "each once"
    );
    assert_eq!(
        (user.music, declined.key()),
        (Some(false), "highlight"),
        "only the highlight setting changes"
    );
    apply_setting(&Setting::TipsOff, &mut user);
    assert_eq!(user.tips, Some(false));
}

// WRITE-17, A3R-92: the start reads the keymap file that the config names under the folder of locks
// that it gets, and gives the keymap to the core with what was wrong in it.
#[test]
fn the_settings_of_the_start_hold_the_keymap_read_under_the_locks() {
    let dir = test_folder::temp("zendo-settings-keymap");
    let _ = std_fs::remove_dir_all(&dir);
    std_fs::create_dir_all(&dir).unwrap();
    let (keymap, locks) = (dir.join("keys.toml"), dir.join("locks"));
    std_fs::write(&keymap, "[read]\nask = [\"alt-x\"]\n").unwrap();
    let user = UserConfig {
        keymap: Some(keymap.display().to_string()),
        ..Default::default()
    };
    let settings = settings_of(&user, &locks);
    assert!(settings.keymap.1.is_empty(), "{:?}", settings.keymap.1);
    assert_eq!(
        settings.keymap.0.key(Pane::Read, "ask").as_deref(),
        Some("alt-x")
    );
    assert_eq!(settings.keymap_file.as_deref(), user.keymap.as_deref());
    let waited = atomic::meet_halfway(
        &locks,
        &keymap,
        Some(b"[read]\nas"),
        b"[read]\nask = [\"alt-y\"]\n",
        || settings_of(&user, &locks),
    );
    assert_eq!(
        waited.keymap.0.key(Pane::Read, "ask").as_deref(),
        Some("alt-y"),
        "the start waits for a write halfway"
    );
    std_fs::remove_file(&keymap).unwrap();
    assert!(
        !settings_of(&user, &locks).keymap.1.is_empty(),
        "a keymap file that is gone is a problem"
    );
    let _ = std_fs::remove_dir_all(&dir);
}
