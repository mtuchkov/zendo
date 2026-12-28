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

// KEEP-6: the checkbox writes `ask_to_keep_settings = false` into the config, also with the answer
// nowhere, which writes no setting.
#[test]
fn the_checkbox_writes_that_the_question_comes_no_more() {
    let (top, context, sources) = start("never", "width = 60\n");
    let config = top.join("config.toml");
    let k = keep(None, Vec::new(), true);
    assert!(keep_settings(&context, &config, &sources, &k).is_empty());
    assert_eq!(text(&config), "width = 60\nask_to_keep_settings = false\n");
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
