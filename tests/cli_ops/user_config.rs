//! The config file of the user that the app reads and writes: the file that `Config` names, not
//! the `~/.zendo/config.toml` of the user who runs the tests (AGENTS.md, Tests).
use crate::common;
use common::{config, repo};
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::app;
use zendo::core::app::{Config, new};
use zendo::core::app::{info, query};
use zendo::core::media::{attention, music};
use zendo::core::screen::tips;
use zendo::core::shared::settings::Settings;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime;
use zendo::runtime::Driver as App;
use zendo::runtime::platform::clock;
use zendo::setup::config::{AgentEnv, UserConfig};

fn app_with_config(root: &Path, user_config: PathBuf) -> App {
    App::new(Config {
        root: root.to_path_buf(),
        notes_dir: root.join("docs/notes"),
        agent: env!("CARGO_BIN_EXE_zendo-mock-agent").to_string(),
        agent_env: Default::default(),
        offline: false,
        notes_repo: None,
        notes_off: None,
        user_config,
        programs: Default::default(),
    })
    .unwrap()
}

// LOFI-11, ATTN-9: the app starts with the settings of the config file that `Config` names.
#[test]
fn the_app_reads_the_config_file_that_config_names() {
    let root = repo("user-config-read", &[]);
    let file = root.join("zendo-config.toml");
    fs::write(&file, "music = false\nsound = false\n").unwrap();
    let mut a = app_with_config(&root, file);
    a.music_msg(music::Msg::Start(music::Output::Test));
    assert_eq!(
        query::sound(&a).music().state(),
        music::State::Stopped,
        "music = false"
    );
    assert!(!query::sound(&a).attention().view().sound, "sound = false");
    let _ = fs::remove_dir_all(&root);
}

// LOFI-11, ATTN-9: without the file, the app starts with the defaults.
#[test]
fn without_the_config_file_the_app_starts_with_the_defaults() {
    let root = repo("user-config-none", &[]);
    let mut a = app_with_config(&root, root.join("zendo-config.toml"));
    a.music_msg(music::Msg::Start(music::Output::Test));
    let asks = query::overlays(&a).has(app::overlays::Overlay::MusicQuestion);
    assert!(
        query::sound(&a).music().state() == music::State::Plays && asks,
        "the music plays and the question comes"
    );
    assert!(query::sound(&a).attention().view().sound);
    let _ = fs::remove_dir_all(&root);
}

// ATTN-8, LOFI-8, TIPS-7: the buttons save their settings in the config file that `Config` names.
#[test]
fn the_settings_go_to_the_config_file_that_config_names() {
    let root = repo("user-config-write", &[]);
    let file = root.join("zendo-config.toml");
    let a = app_with_config(&root, file.clone());
    assert_eq!(
        [
            query::sound(&a).attention().config(),
            query::sound(&a).music().config(),
            query::tips(&a).config(),
            &query::rekey(&a).config().to_path_buf()
        ],
        [&file; 4]
    );
    let mut a = a;
    a.attention_msg(attention::Msg::ToggleSound);
    let text = fs::read_to_string(&file).unwrap();
    assert!(text.contains("sound = false"), "{text}");
    let _ = fs::remove_dir_all(&root);
}

// LOFI-8, ATTN-8, TIPS-7: an app of a config that names no config file has none, so a button
// never writes `~/.zendo/config.toml`.
#[test]
fn a_default_app_names_no_config_file() {
    let user = Settings::default();
    let (a, _) = new::init(
        Config::default(),
        &user,
        app::Machine::default(),
        clock::now(),
        runtime::terminal::app_identity(),
        false,
    );
    let none = PathBuf::new();
    assert_eq!(
        [
            query::sound(&a).attention().config(),
            query::sound(&a).music().config(),
            query::tips(&a).config(),
            &query::rekey(&a).config().to_path_buf()
        ],
        [&none; 4]
    );
    let saved = UserConfig::update(&none, &none, |u| u.sound = Some(false));
    assert!(saved.is_err(), "no file to save to");
}

// PROFILE-11, PROFILE-23: with a profile, the start reads its file over the config, and a button
// writes the profile file when it sets the setting, else the config.
#[test]
fn the_buttons_write_the_file_that_sets_the_setting() {
    let root = repo("user-config-profile", &[]);
    let file = root.join("zendo-config.toml");
    fs::write(&file, "music = false\nsound = true\n").unwrap();
    fs::create_dir_all(root.join("profiles")).unwrap();
    fs::write(
        root.join("profiles/work.toml"),
        "sound = false\ntips = false\n",
    )
    .unwrap();
    let agent_env = AgentEnv {
        profile: Some("work".into()),
        ..Default::default()
    };
    let mut a = App::new(Config {
        agent_env,
        ..config(&root)
    })
    .unwrap();
    assert!(
        !query::sound(&a).attention().view().sound,
        "sound = false of the profile"
    );
    a.tips_msg(tips::Msg::Start);
    assert!(!query::tips(&a).open(), "tips = false of the profile");
    a.attention_msg(attention::Msg::ToggleSound);
    assert_eq!(
        fs::read_to_string(root.join("profiles/work.toml")).unwrap(),
        "sound = true\ntips = false\n"
    );
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "music = false\nsound = true\n",
        "the config stays"
    );
    // Without the setting in the profile file, the button writes the config.
    fs::write(root.join("profiles/work.toml"), "tips = false\n").unwrap();
    a.attention_msg(attention::Msg::ToggleSound);
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "music = false\nsound = false\n"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A start of the app in `root` with the profile `work`, whose file is `profiles/work.toml`.
fn app_with_profile(root: &Path) -> App {
    let agent_env = AgentEnv {
        profile: Some("work".into()),
        ..Default::default()
    };
    App::new(Config {
        agent_env,
        ..config(root)
    })
    .unwrap()
}

// PANES-72, PROFILE-23: while the profile file of the run sets `width`, the width keys write the
// text column into that file, the config stays, and the next start takes the width of the file.
#[test]
fn the_width_keys_write_the_profile_file_that_sets_the_width() {
    let root = repo("user-config-profile-width", &[]);
    let (file, profile) = (
        root.join("zendo-config.toml"),
        root.join("profiles/work.toml"),
    );
    fs::write(&file, "music = false\n").unwrap();
    fs::create_dir_all(root.join("profiles")).unwrap();
    fs::write(&profile, "width = 60\nsound = false\n").unwrap();
    let mut a = app_with_profile(&root);
    assert_eq!(info::column_width(&a), 60, "width = 60 of the profile");
    a.on_key(KeyEvent::new(KeyCode::Char('='), KeyModifiers::ALT));
    a.on_key(KeyEvent::new(KeyCode::Char('='), KeyModifiers::ALT));
    assert_eq!(info::column_width(&a), 68);
    assert_eq!(
        fs::read_to_string(&profile).unwrap(),
        "width = 68\nsound = false\n",
        "only the line of the width changes"
    );
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "music = false\n",
        "the config stays"
    );
    assert_eq!(
        info::column_width(&app_with_profile(&root)),
        68,
        "the next start"
    );
    // The width of the file applies, not a width kept for the repository.
    fs::write(&profile, "width = 50\nsound = false\n").unwrap();
    assert_eq!(
        info::column_width(&app_with_profile(&root)),
        50,
        "the edited file"
    );
    let _ = fs::remove_dir_all(&root);
}

// PANES-22, PANES-72: while neither the profile file nor an overrides file sets `width`, the width
// keys keep the text column for the repository and write no settings file.
#[test]
fn the_width_keys_keep_the_width_for_the_repository_without_a_width_in_the_profile() {
    let root = repo("user-config-profile-no-width", &[]);
    let (file, profile) = (
        root.join("zendo-config.toml"),
        root.join("profiles/work.toml"),
    );
    fs::write(&file, "music = false\nwidth = 60\n").unwrap();
    fs::create_dir_all(root.join("profiles")).unwrap();
    fs::write(&profile, "sound = false\n").unwrap();
    let mut a = app_with_profile(&root);
    a.on_key(KeyEvent::new(KeyCode::Char('='), KeyModifiers::ALT));
    assert_eq!(info::column_width(&a), 64);
    assert_eq!(fs::read_to_string(&profile).unwrap(), "sound = false\n");
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "music = false\nwidth = 60\n"
    );
    assert_eq!(
        info::column_width(&app_with_profile(&root)),
        64,
        "kept for the repository"
    );
    let _ = fs::remove_dir_all(&root);
}
