use super::{
    BTreeMap, Out, Path, PathBuf, Session, Step, agent_program, agent_session, config,
    find_program, recipe_doctor, recipe_step,
};
use crate::setup::answers;
use crate::setup::answers::Answers;
use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use std::{env, fs};
use zendo_test_support::test_folder;

fn folder(name: &str) -> PathBuf {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-font-session-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

/// A mock agent: it keeps its first message in `log` and writes `recipe` into the recipe file.
fn mock(d: &Path, recipes: &Path, recipe: &str) -> PathBuf {
    let path = d.join("mock-agent");
    let script = format!(
        "#!/bin/sh\nprintf '%s\\n---\\n' \"$1\" >> '{log}'\nprintf '%s\\n' '{recipe}' > '{out}'\n",
        log = d.join("log").display(),
        out = recipes.display()
    );
    fs::write(&path, script).unwrap();
    fs::set_permissions(&path, Permissions::from_mode(0o755)).unwrap();
    path
}

fn starts(d: &Path) -> Vec<String> {
    fs::read_to_string(d.join("log"))
        .unwrap_or_default()
        .split("\n---\n")
        .filter(|s| !s.trim().is_empty())
        .map(String::from)
        .collect()
}

/// No variables over the environment of zendo.
static NO_ENV: BTreeMap<String, String> = BTreeMap::new();
/// No answers are remembered.
static NO_ANSWERS: Answers = Answers::none();

fn session<'a>(d: &'a Path, recipes: &'a Path) -> Session<'a> {
    Session {
        program: "claude",
        recipes,
        terminal: "test-term",
        cwd: d,
        env: &NO_ENV,
        answers: &NO_ANSWERS,
    }
}

// ENV-1, PROFILE-7: the agent that writes the font recipe starts with the agent environment, so it
// uses the account of the profile.
#[test]
fn the_agent_of_the_font_recipe_gets_the_agent_env() {
    let d = folder("env");
    let agent = d.join("probe");
    fs::write(
        &agent,
        format!(
            "#!/bin/sh\nprintf '%s' \"$CLAUDE_CONFIG_DIR\" > '{}'\n",
            d.join("seen").display()
        ),
    )
    .unwrap();
    fs::set_permissions(&agent, Permissions::from_mode(0o755)).unwrap();
    let env = BTreeMap::from([("CLAUDE_CONFIG_DIR".to_string(), "/of-work".to_string())]);
    let recipes = d.join("terminal-fonts.toml");
    let s = Session {
        env: &env,
        ..session(&d, &recipes)
    };
    s.start(&Out::new(), &|_| Some(agent.clone())).unwrap();
    assert_eq!(fs::read_to_string(d.join("seen")).unwrap(), "/of-work");
    let _ = fs::remove_dir_all(&d);
}

// CMD-45: a session of the agent of doctor gets only its first message: no flag, so the agent keeps
// the approval mode of its settings. The session of the font recipe and the session of Node.js
// start so.
#[test]
fn a_session_of_the_agent_gets_only_its_first_message() {
    let d = folder("flags");
    let agent = d.join("probe");
    let seen = d.join("seen");
    fs::write(
        &agent,
        format!(
            "#!/bin/sh\nprintf '%s|' \"$#\" \"$@\" > '{}'\n",
            seen.display()
        ),
    )
    .unwrap();
    fs::set_permissions(&agent, Permissions::from_mode(0o755)).unwrap();
    agent_session(&agent, &NO_ENV, "the first message", &d).unwrap();
    assert_eq!(
        fs::read_to_string(&seen).unwrap_or_default(),
        "1|the first message|"
    );
    let _ = fs::remove_dir_all(&d);
}

// FONT-22, FONT-26, FONT-27, FONT-28: no question and no agent without a terminal; no agent after
// no; after yes the agent starts once with the terminal, the fonts, the recipe file and its format,
// and the recipe works at its end.
#[test]
fn setup_fonts_starts_the_agent_for_the_recipe_after_yes() {
    let d = folder("yes");
    let recipes = d.join("terminal-fonts.toml");
    let agent = mock(&d, &recipes, "[test-term]\nescape = \"x{font}\"");
    let s = session(&d, &recipes);
    let found = |_: &str| Some(agent.clone());
    let o = Out::new();
    assert_eq!(
        recipe_step(&o, &mut "y\n".as_bytes(), false, &s, &found),
        Step::NotTerminal
    );
    assert_eq!(
        recipe_step(&o, &mut "n\n".as_bytes(), true, &s, &found),
        Step::Declined
    );
    assert!(
        starts(&d).is_empty(),
        "no agent without a terminal and after no"
    );
    assert_eq!(
        recipe_step(&o, &mut "y\n".as_bytes(), true, &s, &found),
        Step::Works
    );
    let first = starts(&d);
    assert_eq!(first.len(), 1, "{first:?}");
    let m = &first[0];
    for want in [
        "test-term",
        &recipes.display().to_string(),
        "iA Writer Mono S",
        "Iosevka Term",
        "prefix",
        "whole",
        "command",
        "escape",
        "reload",
        "{size}",
    ] {
        assert!(m.contains(want), "the first message names {want}: {m}");
    }
    assert_eq!(
        recipe_step(&o, &mut "y\n".as_bytes(), true, &s, &found),
        Step::Works,
        "a working recipe needs no session"
    );
    assert_eq!(starts(&d).len(), 1);
    let _ = fs::remove_dir_all(&d);
}

// CMD-45: the first messages of the sessions of doctor, for the font recipe and for Node.js, give
// the agent no instruction about approvals: the agent follows the approval mode of its settings.
// The test reads the templates: the values of their placeholders hold no instruction.
#[test]
fn the_first_messages_give_no_approval_instruction() {
    let font = include_str!("../../../resources/font-recipe-prompt.md");
    let node = include_str!("../../../resources/node-install-prompt.md");
    let words = [
        "ask me",
        "ask the user",
        "ask before",
        "ask first",
        "before you",
        "check with me",
        "wait for me",
        "wait for my",
        "without asking",
        "approv",
        "permission",
        "confirm",
        "bypass",
        "skip",
    ];
    for (name, text) in [("font recipe", font), ("Node.js", node)] {
        let lower = text.to_lowercase();
        for w in words {
            assert!(
                !lower.contains(w),
                "the first message of the {name} session says {w:?}:\n{text}"
            );
        }
    }
}

// FONT-33: without the command of the agent on the PATH, no session starts.
#[test]
fn a_missing_agent_names_how_to_install_it() {
    let d = folder("missing");
    let recipes = d.join("terminal-fonts.toml");
    let s = session(&d, &recipes);
    assert_eq!(
        recipe_step(&Out::new(), &mut "y\n".as_bytes(), true, &s, &|_| None),
        Step::NoAgent
    );
    let _ = fs::remove_dir_all(&d);
}

// FONT-44: Codex gets `codex`, every other agent `claude`.
#[test]
fn the_session_starts_the_command_of_the_agent() {
    assert_eq!(agent_program(config::Kind::Codex), "codex");
    assert_eq!(agent_program(config::Kind::Claude), "claude");
    assert_eq!(agent_program(config::Kind::Other), "claude");
}

// FONT-23, FONT-24, FONT-25, FONT-31: doctor names a broken recipe and the repair, starts no agent
// and changes no file; with `--fix --agent` the agent starts once and the recipe works again.
#[test]
fn doctor_checks_the_recipe_and_repairs_it_with_claude() {
    let d = folder("doctor");
    let recipes = d.join("terminal-fonts.toml");
    let broken = format!(
        "[test-term]\nfile = \"{}\"\nprefix = \"font\"\nline = \"font = {{font}}\"\n",
        d.join("gone.conf").display()
    );
    fs::write(&recipes, &broken).unwrap();
    let agent = mock(&d, &recipes, "[test-term]\nescape = \"x{font}\"");
    let s = session(&d, &recipes);
    let found = |_: &str| Some(agent.clone());
    assert!(
        !recipe_doctor(&Out::new(), &s, false, &found),
        "a broken recipe"
    );
    assert!(starts(&d).is_empty(), "plain doctor starts no agent");
    assert_eq!(
        fs::read_to_string(&recipes).unwrap(),
        broken,
        "plain doctor changes no file"
    );
    assert!(
        recipe_doctor(&Out::new(), &s, true, &found),
        "the agent repaired it"
    );
    assert_eq!(starts(&d).len(), 1);
    assert!(
        recipe_doctor(
            &Out::new(),
            &session(&d, &d.join("none.toml")),
            false,
            &found
        ),
        "no recipe is no failure"
    );
    let _ = fs::remove_dir_all(&d);
}

// ENV-1: zendo looks for the program of the agent on the PATH of the agent environment.
#[test]
fn the_program_of_the_agent_is_on_the_path_of_the_agent_env() {
    let d = folder("path");
    fs::write(d.join("zendo-test-agent"), "").unwrap();
    let env = BTreeMap::from([("PATH".to_string(), d.display().to_string())]);
    assert_eq!(
        find_program(&env, "zendo-test-agent"),
        Some(d.join("zendo-test-agent"))
    );
    assert_eq!(find_program(&NO_ENV, "zendo-test-agent"), None);
    let _ = fs::remove_dir_all(&d);
}

// CMD-32, FONT-22: after a no for a terminal, the question of the recipe comes again only for
// another terminal.
#[test]
fn the_recipe_question_comes_again_only_for_another_terminal() {
    let d = folder("again");
    let recipes = d.join("terminal-fonts.toml");
    let agent = mock(&d, &recipes, "[test-term]\nescape = \"x{font}\"");
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    let s = Session {
        answers: &answers,
        ..session(&d, &recipes)
    };
    let found = |_: &str| Some(agent.clone());
    let o = Out::new();
    assert_eq!(
        recipe_step(&o, &mut "n\n".as_bytes(), true, &s, &found),
        Step::Declined
    );
    assert_eq!(
        recipe_step(&o, &mut "y\n".as_bytes(), true, &s, &found),
        Step::Declined,
        "the same terminal: no question"
    );
    assert!(starts(&d).is_empty());
    let other = Session {
        terminal: "other-term",
        ..s
    };
    assert_eq!(
        recipe_step(&o, &mut "y\n".as_bytes(), true, &other, &found),
        Step::Broken("no recipe for other-term in ".to_string() + &recipes.display().to_string()),
        "another terminal: the question comes, and the agent starts"
    );
    assert_eq!(starts(&d).len(), 1);
    let _ = fs::remove_dir_all(&d);
}

// CMD-32: a kept no for a terminal goes when its recipe works; when the recipe breaks again, the
// question comes again. A yes is not kept: a broken recipe asks again.
#[test]
fn a_working_recipe_forgets_the_no() {
    let d = folder("forget");
    let recipes = d.join("terminal-fonts.toml");
    let agent = mock(&d, &recipes, "[test-term]\nescape = \"x{font}\"");
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    let s = Session {
        answers: &answers,
        ..session(&d, &recipes)
    };
    let found = |_: &str| Some(agent.clone());
    let o = Out::new();
    assert_eq!(
        recipe_step(&o, &mut "n\n".as_bytes(), true, &s, &found),
        Step::Declined
    );
    fs::write(&recipes, "[test-term]\nescape = \"x{font}\"\n").unwrap();
    assert_eq!(
        recipe_step(&o, &mut "".as_bytes(), true, &s, &found),
        Step::Works
    );
    fs::remove_file(&recipes).unwrap();
    assert_eq!(
        recipe_step(&o, &mut "y\n".as_bytes(), true, &s, &found),
        Step::Works,
        "the no went: the question came, and the agent ran"
    );
    fs::remove_file(&recipes).unwrap();
    assert_eq!(
        recipe_step(&o, &mut "n\n".as_bytes(), true, &s, &found),
        Step::Declined,
        "a yes is not kept: the question came"
    );
    let _ = fs::remove_dir_all(&d);
}

// CMD-33: a yes after which the recipe of the terminal does not work leaves a mark, so that zendo
// asks again at its next start; a working recipe drops it.
#[test]
fn a_recipe_that_does_not_work_after_yes_leaves_a_mark() {
    let d = folder("mark");
    let recipes = d.join("terminal-fonts.toml");
    let agent = mock(&d, &recipes, "[other-term]\nescape = \"x{font}\"");
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    let s = Session {
        answers: &answers,
        ..session(&d, &recipes)
    };
    let o = Out::new();
    assert_ne!(
        recipe_step(&o, &mut "y\n".as_bytes(), true, &s, &|_| Some(
            agent.clone()
        )),
        Step::Works
    );
    assert_eq!(answers.retries(), [answers::recipe_mark("test-term")]);
    fs::write(&recipes, "[test-term]\nescape = \"x{font}\"\n").unwrap();
    assert_eq!(
        recipe_step(&o, &mut "".as_bytes(), true, &s, &|_| None),
        Step::Works
    );
    assert!(answers.retries().is_empty());
    let _ = fs::remove_dir_all(&d);
}

// CMD-33: a no to the question of the recipe is an answer to its mark: the mark goes.
#[test]
fn a_no_to_the_recipe_drops_the_mark() {
    let d = folder("no-drops");
    let recipes = d.join("terminal-fonts.toml");
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    answers
        .mark_retry(&answers::recipe_mark("test-term"))
        .unwrap();
    let s = Session {
        answers: &answers,
        ..session(&d, &recipes)
    };
    assert_eq!(
        recipe_step(&Out::new(), &mut "n\n".as_bytes(), true, &s, &|_| None),
        Step::Declined
    );
    assert!(answers.retries().is_empty());
    let _ = fs::remove_dir_all(&d);
}
