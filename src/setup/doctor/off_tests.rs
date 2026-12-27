use super::{Out, Paths, agents_off, check_layer_files, check_off, config};
use crate::setup::answers::Answers;
use crate::setup::config::trust::Terminal;
use std::path::{Path, PathBuf};
use std::{env, fs};
use zendo_test_support::test_folder;

fn env_off(keys: &[&str]) -> config::AgentEnv {
    let off = keys
        .iter()
        .map(|k| {
            (
                k.to_string(),
                format!("/h/.zendo/profiles/work.toml line 2: {k}: bad: no agent starts"),
            )
        })
        .collect();
    config::AgentEnv {
        profile: Some("work".into()),
        off,
        ..Default::default()
    }
}

/// The paths of a doctor run with `env`, whose agents are off for `agents_off`.
fn paths(env: config::AgentEnv, agents_off: Option<String>) -> Paths {
    let p = PathBuf::from("/r");
    Paths {
        root: p.clone(),
        notes_dir: p.join("docs/notes"),
        repo_notes: p.join("docs/notes"),
        env,
        agents_off,
        settings: p.join("config.toml"),
        locks: p.join("locks"),
        answers: Default::default(),
    }
}

/// The decision about the agents for `env`, with `answer` typed in a terminal, or no terminal.
fn decide(env: &config::AgentEnv, answer: Option<&str>) -> (Option<String>, String) {
    let (mut input, mut out) = (answer.unwrap_or("").as_bytes(), Vec::new());
    let terminal = answer.is_some().then_some(Terminal {
        input: &mut input,
        out: &mut out,
    });
    let off = agents_off(env, true, terminal, &Answers::none());
    (off, String::from_utf8(out).unwrap())
}

// PROFILE-21: with an error in `env`, doctor asks whether to start the agents of its checks without
// the variables of the profile, and starts them only after `y`; without a terminal, or with another
// answer, no agent starts. With an error in `agent`, no agent starts, with no question.
#[test]
fn doctor_asks_before_an_agent_runs_without_the_env_of_the_profile() {
    let env = env_off(&["env"]);
    let (off, asked) = decide(&env, Some("y\n"));
    assert!(
        off.is_none()
            && asked.contains("[y/N]")
            && asked.contains("without the variables of the profile work"),
        "{asked}"
    );
    let (off, _) = decide(&env, Some("n\n"));
    assert!(off.is_some_and(|o| o.contains("no agent starts")));
    let (off, asked) = decide(&env, None);
    assert!(off.is_some() && asked.is_empty());
    let (off, asked) = decide(&env_off(&["agent", "env"]), Some("y\n"));
    assert!(
        off.is_some() && asked.is_empty(),
        "no question for a broken agent: {asked}"
    );
    assert_eq!(
        decide(&env_off(&["notes"]), None).0,
        None,
        "other settings do not stop the agents"
    );
    // A command that is no doctor asks nothing.
    let (mut input, mut out) = ("y\n".as_bytes(), Vec::new());
    assert!(
        agents_off(
            &env,
            false,
            Some(Terminal {
                input: &mut input,
                out: &mut out
            }),
            &Answers::none()
        )
        .is_some()
            && out.is_empty()
    );
}

// PROFILE-20: doctor names each strict setting with an error, with its file, line, the feature that
// is off, and the fix.
#[test]
fn doctor_explains_each_strict_setting_with_an_error() {
    let mut o = Out::new();
    let env = env_off(&["notes", "env", "auto_recap"]);
    check_off(&paths(env.clone(), Some("env: bad".into())), &mut o);
    assert!(o.failed);
    let text = o.text();
    for want in [
        "notes: bad",
        "env: bad",
        "auto_recap: bad",
        "profiles/work.toml line 2",
        "[notes]",
        "[env]",
        "no agent starts",
        "auto_recap is true or false",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    // PROFILE-21: after `y`, the error says that the checks start the agent without the profile.
    let mut o = Out::new();
    check_off(&paths(env, None), &mut o);
    let text = o.text();
    assert!(
        text.contains("env: bad: the checks start the agent without the variables")
            && !text.contains("env: bad: no agent starts"),
        "{text}"
    );
}

// PROFILE-14: `[profile_dirs]` with an error stops the agents when no `--profile` names the
// profile: zendo cannot know which profile the folder has.
#[test]
fn a_broken_profile_dirs_stops_the_agents_without_a_profile() {
    let mut env = env_off(&["profile_dirs"]);
    assert_eq!(
        env.agents_error().map(|(k, _)| k),
        None,
        "--profile names the profile"
    );
    env.profile = None;
    assert_eq!(env.agents_error().map(|(k, _)| k), Some("profile_dirs"));
    assert!(decide(&env, None).0.is_some());
}

// PROFILE-15, PROFILE-20: doctor names the other problems of the profile file of the run too, each
// once, with the file and the line; a strict setting is named only as off.
#[test]
fn doctor_names_the_problems_of_the_profile_file() {
    let dir = test_folder::own(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-files/off-problems-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("profiles")).unwrap();
    fs::write(dir.join("config.toml"), "").unwrap();
    fs::write(
        dir.join("profiles/work.toml"),
        "width = \"wide\"\nagent = 5\n[notes]\npath = \"/b\n",
    )
    .unwrap();
    let env = config::AgentEnv {
        profile: Some("work".into()),
        off: [("agent".to_string(), "agent: off".to_string())].into(),
        ..Default::default()
    };
    let o = Out::new();
    check_layer_files(&env, &dir.join("locks"), &dir.join("config.toml"), &o);
    // The folder of the test is no word of doctor: a checkout path can hold any word.
    let text = o.text().replace(&dir.display().to_string(), "<dir>");
    assert!(
        text.contains("profiles/work.toml line 1") && text.contains("width"),
        "{text}"
    );
    assert!(
        !text.contains("agent") && !text.contains("line 4"),
        "the strict ones are named as off only: {text}"
    );
}

// PROFILE-20, REPO-8, REPO-9: doctor names the problems of each layer of the run, each with its
// file and line: the profile file, the repository file and the overrides files.
#[test]
fn doctor_names_the_problems_of_every_layer() {
    let dir = test_folder::own(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "target/test-files/off-layers-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("profiles")).unwrap();
    fs::create_dir_all(dir.join("overrides")).unwrap();
    fs::create_dir_all(dir.join("main")).unwrap();
    fs::write(dir.join("config.toml"), "").unwrap();
    fs::write(dir.join("profiles/work.toml"), "width = \"wide\"\n").unwrap();
    fs::write(dir.join("main/zendo.toml"), "sound = 5\nnotes = false\n").unwrap();
    fs::write(dir.join("config.overrides.toml"), "\nsonud = true\n").unwrap();
    fs::write(dir.join("overrides/work.toml"), "\n\nmusic = 3\n").unwrap();
    let allowed = vec![config::repo_file::hash(b"sound = 5\nnotes = false\n")];
    let repo = config::repo_file::RepoFile {
        root: dir.join("main"),
        home: dir.clone(),
        user: Some("u".into()),
        allowed,
    };
    let env = config::AgentEnv {
        profile: Some("work".into()),
        repo: Some(repo),
        ..Default::default()
    };
    let o = Out::new();
    check_layer_files(&env, &dir.join("locks"), &dir.join("config.toml"), &o);
    let text = o.text();
    for line in [
        "profiles/work.toml line 1",
        "main/zendo.toml line 1",
        "main/zendo.toml line 2",
        "config.overrides.toml line 2",
        "overrides/work.toml line 3",
    ] {
        assert!(text.contains(line), "{line}: {text}");
    }
}

// CMD-32, PROFILE-21: doctor keeps the answer for the profile and its error, and asks again only
// when one of them changes.
#[test]
fn doctor_asks_about_the_profile_again_only_when_its_error_changes() {
    let d =
        test_folder::own(env::temp_dir().join(format!("zendo-off-answers-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&d);
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    let ask = |env: &config::AgentEnv, typed: &str| {
        let (mut input, mut out) = (typed.as_bytes(), Vec::new());
        let off = agents_off(
            env,
            true,
            Some(Terminal {
                input: &mut input,
                out: &mut out,
            }),
            &answers,
        );
        (off.is_none(), String::from_utf8(out).unwrap())
    };
    let env = env_off(&["env"]);
    assert!(ask(&env, "y\n").0);
    let (starts, asked) = ask(&env, "n\n");
    assert!(
        starts && asked.is_empty(),
        "the same state: the yes counts, no question: {asked}"
    );
    let mut other = env_off(&["env"]);
    other.off.insert(
        "env".into(),
        "/h/.zendo/profiles/work.toml line 5: env: bad: no agent starts".into(),
    );
    let (starts, asked) = ask(&other, "n\n");
    assert!(
        !starts && asked.contains("[y/N]"),
        "another error: the question comes again: {asked}"
    );
}

// LSP-2, LSP-23, PROFILE-20: an error in `[lsp]` names the keys that an entry needs, and the keys
// that it may have: on, off and the table options.
#[test]
fn doctor_explains_an_error_of_lsp() {
    let mut o = Out::new();
    check_off(&paths(env_off(&["lsp"]), None), &mut o);
    assert!(
        o.failed
            && o.text()
                .contains("[lsp.<lang>] has command, extensions and detect"),
        "{}",
        o.text()
    );
    assert!(
        o.text().contains("options is a table of JSON values"),
        "{}",
        o.text()
    );
}
