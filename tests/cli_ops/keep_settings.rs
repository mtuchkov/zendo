//! The settings of the run and the question at the quit (docs/zendo/run-settings.md): the width
//! keys change the run only, and the answer of the question keeps the widths in the project, in the
//! profile or nowhere. The config is the file that `Config` names, in the folder of the test.
use crate::common;
use common::repo;
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::app::overlays::Overlay;
use zendo::core::app::query;
use zendo::core::app::{Config, info};
use zendo::core::shared::agent_env::RepoFile;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers};
use zendo::runtime::Driver as App;
use zendo::setup::config::AgentEnv;

/// A repository of the test with a note, and its config with `config` (none: no config file).
fn start(name: &str, config: Option<&str>) -> (PathBuf, PathBuf) {
    let root = repo(name, &[("docs/notes/2026-11-12-a.md", "# A\n")]);
    let file = root.join("zendo-config.toml");
    if let Some(text) = config {
        fs::write(&file, text).unwrap();
    }
    (root, file)
}

/// The app of `root` with the config `file`, in the main checkout `root`, as a start in a
/// repository reads it (REPO-1).
fn app(root: &Path, file: &Path) -> App {
    let repo = RepoFile {
        root: root.to_path_buf(),
        home: root.to_path_buf(),
        user: Some("tester".into()),
        allowed: Vec::new(),
    };
    App::new(Config {
        root: root.to_path_buf(),
        notes_dir: root.join("docs/notes"),
        agent: env!("CARGO_BIN_EXE_zendo-mock-agent").to_string(),
        agent_env: AgentEnv {
            repo: Some(repo),
            ..Default::default()
        },
        offline: false,
        notes_repo: None,
        notes_off: None,
        user_config: file.to_path_buf(),
        programs: Default::default(),
    })
    .unwrap()
}

fn press(a: &mut App, code: KeyCode, modifiers: KeyModifiers) {
    a.on_key(KeyEvent::new(code, modifiers));
}

fn wider(a: &mut App) {
    press(a, KeyCode::Char('='), KeyModifiers::ALT);
}

fn quit(a: &mut App) {
    press(a, KeyCode::Char('q'), KeyModifiers::CONTROL);
}

fn asks(a: &App) -> bool {
    query::overlays(a).top() == Some(Overlay::KeepSettings)
}

fn text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

// KEEP-1, KEEP-2, KEEP-4, KEEP-5, KEEP-13, PANES-22: the width keys change the run and write no file; the
// quit asks; `esc` goes back to zendo with the width of the run; the answer profile writes the
// width into the config, changes no other line, and quits; the next run starts with it.
#[test]
fn the_answer_profile_keeps_the_width_of_the_run() {
    let (root, file) = start("keep-profile", Some("# mine\nwidth = 60\nsound = false\n"));
    let mut a = app(&root, &file);
    wider(&mut a);
    assert_eq!(info::column_width(&a), 64);
    assert_eq!(
        text(&file),
        "# mine\nwidth = 60\nsound = false\n",
        "no write"
    );
    let db = text(&root.join(".zendo/db.json"));
    assert!(!db.contains("column"), "no width for the repository: {db}");
    assert_eq!(info::column_width(&app(&root, &file)), 60, "another run");
    quit(&mut a);
    assert!(asks(&a) && !query::quit(&a), "the question before the quit");
    press(&mut a, KeyCode::Esc, KeyModifiers::NONE);
    assert!(!asks(&a) && !query::quit(&a), "back to zendo");
    assert_eq!(info::column_width(&a), 64);
    quit(&mut a);
    assert!(asks(&a));
    press(&mut a, KeyCode::Char('u'), KeyModifiers::NONE);
    assert!(!asks(&a) && query::quit(&a), "the quit goes on");
    assert_eq!(text(&file), "# mine\nwidth = 64\nsound = false\n");
    assert_eq!(info::column_width(&app(&root, &file)), 64);
    let _ = fs::remove_dir_all(&root);
}

// KEEP-3, KEEP-10, REPO-1: the answer project writes the marked widths into `.zendo/overrides.toml`
// of the main checkout, which git ignores; it applies over the config in the next run; the code
// width comes from `code_width`.
#[test]
fn the_answer_project_keeps_the_widths_in_the_project() {
    let (root, file) = start("keep-project", Some("width = 60\ncode_width = 100\n"));
    let mut a = app(&root, &file);
    a.open_file(root.join("docs/notes/2026-11-12-a.md"));
    wider(&mut a);
    assert_eq!(info::code_width(&a), 100);
    quit(&mut a);
    assert!(asks(&a));
    press(&mut a, KeyCode::Char('p'), KeyModifiers::NONE);
    let project = root.join(".zendo/overrides.toml");
    let kept = text(&project);
    assert!(kept.contains("width = 64\n"), "{kept}");
    assert!(!kept.contains("code_width"), "{kept}");
    assert_eq!(text(&file), "width = 60\ncode_width = 100\n");
    let ignored = text(&root.join(".zendo/.gitignore"));
    assert!(ignored.lines().any(|l| l == "overrides.toml"), "{ignored}");
    let next = app(&root, &file);
    assert_eq!(
        (info::column_width(&next), info::code_width(&next)),
        (64, 100)
    );
    let _ = fs::remove_dir_all(&root);
}

// KEEP-6, KEEP-7, KEEP-11, KEEP-12: the checkbox below the rule writes `ask_to_keep_settings = false` into the
// config with the answer nowhere, which keeps no width; the next run quits with no question.
#[test]
fn do_not_suggest_again_ends_the_question() {
    let (root, file) = start("keep-never", None);
    let mut a = app(&root, &file);
    wider(&mut a);
    quit(&mut a);
    press(&mut a, KeyCode::Down, KeyModifiers::NONE);
    press(&mut a, KeyCode::Char(' '), KeyModifiers::NONE);
    press(&mut a, KeyCode::Char('n'), KeyModifiers::NONE);
    assert!(query::quit(&a));
    let config = text(&file);
    assert!(config.contains("ask_to_keep_settings = false"), "{config}");
    assert!(!config.contains("width"), "{config}");
    let mut next = app(&root, &file);
    wider(&mut next);
    quit(&mut next);
    assert!(!asks(&next) && query::quit(&next), "no question");
    let _ = fs::remove_dir_all(&root);
}

// KEEP-8: a run that ends without the quit, as at an error of its draw, asks nothing and writes no
// width.
#[test]
fn a_way_out_asks_nothing_and_keeps_no_width() {
    use zendo::core::app::{Msg, leaving_group};
    let (root, file) = start("keep-way-out", Some("width = 60\n"));
    let mut a = app(&root, &file);
    wider(&mut a);
    a.send(Msg::leaving(leaving_group::Msg::way_out()));
    assert!(
        !asks(&a) && query::quit(&a),
        "the quit goes on with no question"
    );
    assert_eq!(text(&file), "width = 60\n");
    assert!(!root.join(".zendo/overrides.toml").exists());
    let _ = fs::remove_dir_all(&root);
}

// KEEP-2, KEEP-1: `q` in read mode, the action `read.quit`, asks the question too after a change of
// the width, as the quit key does.
#[test]
fn q_in_read_mode_asks_the_question() {
    let (root, file) = start("keep-read-q", Some("width = 60\n"));
    let mut a = app(&root, &file);
    a.open_file(root.join("docs/notes/2026-11-12-a.md"));
    a.focus_on(zendo::core::app::Focus::Note);
    wider(&mut a);
    press(&mut a, KeyCode::Char('q'), KeyModifiers::NONE);
    assert!(asks(&a) && !query::quit(&a), "the question before the quit");
    press(&mut a, KeyCode::Char('n'), KeyModifiers::NONE);
    assert!(query::quit(&a));
    let _ = fs::remove_dir_all(&root);
}
