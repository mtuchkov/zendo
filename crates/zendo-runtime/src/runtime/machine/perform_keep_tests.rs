use super::keep_settings;
use crate::core::app::Setting;
use crate::core::shared::setting::{Keep, Level};
use crate::runtime::perform::Context;
use crate::setup::config::layers::Sources;
use crate::setup::config::repo_file::RepoFile;
use std::fs;
use std::path::{Path, PathBuf};
use zendo_test_support::test_folder;

/// A fresh folder of the test with a main checkout `main` and a config; the layers of a run there.
fn start(name: &str, config: &str) -> (PathBuf, Context, Sources) {
    let top = test_folder::temp(&format!("zendo-keep-{name}"));
    let _ = fs::remove_dir_all(&top);
    fs::create_dir_all(top.join("main")).unwrap();
    fs::write(top.join("config.toml"), config).unwrap();
    let mut context = Context::new(top.join("main"));
    context.locks = top.join("locks");
    let repo = RepoFile {
        root: top.join("main"),
        home: top.clone(),
        user: Some("u".into()),
        allowed: Vec::new(),
    };
    let sources = Sources {
        profile: None,
        repo: Some(repo),
    };
    (top, context, sources)
}

fn keep(level: Option<Level>, settings: Vec<Setting>, never_ask: bool) -> Keep {
    Keep {
        level,
        settings,
        never_ask,
    }
}

fn text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

// KEEP-3: the answer project writes each setting into `.zendo/overrides.toml` of the main
// checkout, with a head of its own, and git does not see the file; the config stays.
#[test]
fn the_answer_project_writes_the_file_of_the_project() {
    let (top, context, sources) = start("project", "width = 60\n");
    let config = top.join("config.toml");
    let settings = vec![Setting::Width(64), Setting::CodeWidth(100)];
    let failed = keep_settings(
        &context,
        &config,
        &sources,
        &keep(Some(Level::Project), settings, false),
    );
    assert!(failed.is_empty(), "{failed:?}");
    let project = text(&top.join("main/.zendo/overrides.toml"));
    assert!(
        project.starts_with("# zendo overrides of this project"),
        "{project}"
    );
    assert!(
        project.contains("width = 64\n") && project.contains("code_width = 100\n"),
        "{project}"
    );
    assert_eq!(text(&config), "width = 60\n");
    let ignored = text(&top.join("main/.zendo/.gitignore"));
    assert!(ignored.lines().any(|l| l == "overrides.toml"), "{ignored}");
    let _ = fs::remove_dir_all(&top);
}

// KEEP-4, CMD-19: the answer profile writes the setting where REPO-3 says without the file of the
// project, here the config, and takes only its line out of the file of the project.
#[test]
fn the_answer_profile_takes_the_setting_out_of_the_project() {
    let (top, context, sources) = start("profile", "# mine\nwidth = 60\n");
    let config = top.join("config.toml");
    let project = top.join("main/.zendo/overrides.toml");
    fs::create_dir_all(project.parent().unwrap()).unwrap();
    fs::write(&project, "# kept\n\nsound = false\nwidth = 70\n").unwrap();
    let k = keep(Some(Level::Profile), vec![Setting::Width(64)], false);
    assert!(keep_settings(&context, &config, &sources, &k).is_empty());
    assert_eq!(text(&config), "# mine\nwidth = 64\n");
    assert_eq!(text(&project), "# kept\n\nsound = false\n");
    let _ = fs::remove_dir_all(&top);
}

// KEEP-6: the checkbox writes `ask_to_keep_settings = false` into the config with a comment line
// above it, once, also with the answer nowhere, which writes no setting.
#[test]
fn the_checkbox_writes_that_the_question_comes_no_more() {
    let (top, context, sources) = start("never", "width = 60\n");
    let config = top.join("config.toml");
    let k = keep(None, Vec::new(), true);
    assert!(keep_settings(&context, &config, &sources, &k).is_empty());
    let written = text(&config);
    assert!(written.starts_with("width = 60\n# "), "{written}");
    assert!(
        written.ends_with("\nask_to_keep_settings = false\n"),
        "{written}"
    );
    let comment = written.lines().nth(1).unwrap();
    assert!(
        comment.contains("true"),
        "the comment says how to ask again: {comment}"
    );
    // A second answer adds no second comment.
    assert!(keep_settings(&context, &config, &sources, &k).is_empty());
    assert_eq!(text(&config), written);
    assert!(!top.join("main/.zendo/overrides.toml").exists());
    let _ = fs::remove_dir_all(&top);
}

// KEEP-9, FAIL-2: a write that fails keeps the file as it was, and the answer names the setting
// and the file.
#[test]
fn a_write_that_fails_keeps_the_file_and_names_it() {
    let (top, context, sources) = start("fails", "width = 60\n");
    let config = top.join("config.toml");
    // A folder in the place of the file of the project: zendo cannot write it.
    fs::create_dir_all(top.join("main/.zendo/overrides.toml")).unwrap();
    let k = keep(Some(Level::Project), vec![Setting::Width(64)], false);
    let failed = keep_settings(&context, &config, &sources, &k);
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(
        failed[0].starts_with("the text width 64 is not kept: "),
        "{failed:?}"
    );
    assert!(failed[0].contains("overrides.toml"), "{failed:?}");
    assert_eq!(text(&config), "width = 60\n");
    let _ = fs::remove_dir_all(&top);
}

// KEEP-4, REPO-3: the answer profile writes a setting that an overrides file of the user sets into
// that file, the one that REPO-3 names, and not into the config.
#[test]
fn the_answer_profile_writes_the_overrides_file_that_sets_it() {
    let (top, context, sources) = start("profile-overrides", "width = 60\n");
    let config = top.join("config.toml");
    let overrides = top.join("config.overrides.toml");
    fs::write(&overrides, "width = 70\n").unwrap();
    let k = keep(Some(Level::Profile), vec![Setting::Width(64)], false);
    assert!(keep_settings(&context, &config, &sources, &k).is_empty());
    assert_eq!(text(&overrides), "width = 64\n");
    assert_eq!(text(&config), "width = 60\n");
    let _ = fs::remove_dir_all(&top);
}

// KEEP-15, REPO-3: a button changes a setting that `.zendo/overrides.toml` sets in that file, the
// last layer, so that the new value applies; the config stays.
#[test]
fn a_button_writes_the_file_of_the_project_that_sets_the_setting() {
    use crate::runtime::machine::perform_settings::set_config;
    let (top, context, sources) = start("button-project", "sound = true\n");
    let config = top.join("config.toml");
    let project = top.join("main/.zendo/overrides.toml");
    fs::create_dir_all(project.parent().unwrap()).unwrap();
    fs::write(&project, "sound = true\n").unwrap();
    let failure = set_config(&context, &config, &sources, &Setting::Sound(false));
    assert_eq!(failure, None);
    assert_eq!(text(&project), "sound = false\n");
    assert_eq!(text(&config), "sound = true\n");
    let _ = fs::remove_dir_all(&top);
}

// KEEP-13, KEEP-4: the file that the answer profile names is the file that it writes: an
// overrides file of the user that sets the setting, else the profile file or the config, shown
// from the folder of the config; the file of the project never.
#[test]
fn the_question_names_the_file_of_the_answer_profile() {
    use crate::setup::config::layers::keep_files;
    let (top, context, sources) = start("named", "width = 60\n");
    let config = top.join("config.toml");
    let project = top.join("main/.zendo/overrides.toml");
    fs::create_dir_all(project.parent().unwrap()).unwrap();
    fs::write(&project, "width = 80\n").unwrap();
    let named = |s: &Sources| keep_files(&context.locks, &config, s);
    assert_eq!(
        named(&sources).get("width").map(String::as_str),
        Some("config.toml")
    );
    fs::write(top.join("config.overrides.toml"), "code_width = 90\n").unwrap();
    let both = named(&sources);
    assert_eq!(
        both.get("code_width").map(String::as_str),
        Some("config.overrides.toml")
    );
    let work = Sources {
        profile: Some("work".into()),
        ..sources.clone()
    };
    fs::create_dir_all(top.join("profiles")).unwrap();
    fs::write(top.join("profiles/work.toml"), "width = 70\n").unwrap();
    assert_eq!(
        named(&work).get("width").map(String::as_str),
        Some("profiles/work.toml")
    );
    let _ = fs::remove_dir_all(&top);
}

// KEEP-15, REPO-1, LSP-12: a setting that is not of zendo itself, as the language server of a
// language, never goes into `.zendo/overrides.toml`, where zendo does not read it, also when that
// file holds it.
#[test]
fn a_setting_not_of_zendo_itself_never_goes_into_the_project() {
    use crate::setup::config::layers::file_for_path_in;
    let (top, context, sources) = start("lsp-project", "width = 60\n");
    let config = top.join("config.toml");
    let project = top.join("main/.zendo/overrides.toml");
    fs::create_dir_all(project.parent().unwrap()).unwrap();
    fs::write(&project, "sound = true\n\n[lsp.rust]\ncommand = \"x\"\n").unwrap();
    let lsp = file_for_path_in(&context.locks, &config, &sources, &["lsp", "rust"]);
    assert_eq!(lsp, config);
    let sound = file_for_path_in(&context.locks, &config, &sources, &["sound"]);
    assert_eq!(sound, project, "a setting of zendo itself goes there");
    let _ = fs::remove_dir_all(&top);
}

// KEEP-3, REPO-1: git does not see the file of the project before it is written: when the line of
// `.zendo/.gitignore` cannot be written, the file of the project is not written, and the answer
// names the failure.
#[test]
fn the_file_of_the_project_waits_for_the_line_that_hides_it() {
    let (top, context, sources) = start("ignore-first", "width = 60\n");
    let config = top.join("config.toml");
    // A folder in the place of `.gitignore`: zendo cannot write it.
    fs::create_dir_all(top.join("main/.zendo/.gitignore")).unwrap();
    let k = keep(Some(Level::Project), vec![Setting::Width(64)], false);
    let failed = keep_settings(&context, &config, &sources, &k);
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert!(failed[0].contains(".gitignore"), "{failed:?}");
    assert!(!top.join("main/.zendo/overrides.toml").exists());
    let _ = fs::remove_dir_all(&top);
}

// KEEP-13, FAIL-1: the start reads no file to name that is not a regular file, as the loader of
// the layers does: a fifo in the place of an overrides file does not hold the start.
#[test]
fn the_names_of_the_start_read_no_fifo() {
    use crate::setup::config::layers::keep_files;
    use std::sync::mpsc;
    use std::thread;
    use zendo_test_support::testing::waits::{WITHIN, fifo};
    let (top, context, sources) = start("named-fifo", "width = 60\n");
    let config = top.join("config.toml");
    fifo(&top.join("config.overrides.toml"));
    let (tx, rx) = mpsc::channel();
    let locks = context.locks.clone();
    let at = config.clone();
    thread::spawn(move || {
        let _ = tx.send(keep_files(&locks, &at, &sources));
    });
    let named = rx
        .recv_timeout(WITHIN)
        .expect("the names of the files of the answer profile, with no wait for the fifo");
    assert_eq!(named.get("width").map(String::as_str), Some("config.toml"));
    let _ = fs::remove_dir_all(&top);
}
