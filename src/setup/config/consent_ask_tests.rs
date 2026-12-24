//! The question of the consent to the repository file (docs/zendo/repo-consent.md).
use super::super::layers::load_in;
use super::super::repo_file::hash;
use super::super::trust::{Command, Owner, Terminal, run_env};
use super::super::{AgentEnv, UserConfig};
use crate::atomic;
use crate::test_folder;
use std::os::unix::fs as unix_fs;
use std::path::{Path, PathBuf};
use std::{env, fs as std_fs};

/// A clean folder of the test `name` with a repository at `main`, outside every other repository:
/// what an interrupted run left goes first.
fn fresh(name: &str) -> (PathBuf, PathBuf) {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-consent-{name}-{}", test_folder::tag())),
    );
    let _ = std_fs::remove_dir_all(&dir);
    std_fs::create_dir_all(dir.join("home/.zendo")).unwrap();
    let dir = std_fs::canonicalize(&dir).unwrap();
    test_folder::tests::make_repo(&dir.join("main"));
    (dir.clone(), dir.join("main"))
}

fn config(t: &Path) -> PathBuf {
    t.join("home/.zendo/config.toml")
}

/// The trust of `t` by the user `u`, as a line of the config.
fn trust(t: &Path) -> String {
    format!(
        "trusted_dirs = [{{ dir = \"{}\", user = \"u\" }}]\n",
        t.display()
    )
}

/// A start of zendo in `main` with `cmd`: the answer `answer` in a terminal, or no terminal. The
/// agent environment, the width of the run, and what zendo wrote to the terminal.
fn start(
    t: &Path,
    main: &Path,
    cmd: Command,
    answer: Option<&str>,
) -> (AgentEnv, Option<u16>, String) {
    let (path, locks, home) = (config(t), t.join("locks"), t.join("home"));
    let who = Owner {
        config: &path,
        locks: &locks,
        home: Some(&home),
        user: Some("u"),
    };
    let cfg = UserConfig::read_in(&locks, &path).0;
    let (mut input, mut out) = (answer.unwrap_or("").as_bytes(), Vec::new());
    let terminal = answer.is_some().then_some(Terminal {
        input: &mut input,
        out: &mut out,
    });
    let env = run_env(&cfg, who, main, None, cmd, terminal).unwrap();
    let width = load_in(&locks, &path, &env.sources()).cfg.width;
    (env, width, String::from_utf8(out).unwrap())
}

const ZENDO: Command = Command {
    checks: false,
    saves: true,
};
const DOCTOR: Command = Command {
    checks: true,
    saves: false,
};

// REPO-5, REPO-6: `a new repository file asks and a change asks again`: `y` uses the file and keeps
// a record for its content; a new content asks again; `never` keeps a record and asks no more.
#[test]
fn a_new_repository_file_asks_and_a_change_asks_again() {
    let (t, main) = fresh("asks");
    std_fs::write(config(&t), trust(&t)).unwrap();
    std_fs::write(main.join("zendo.toml"), "width = 90\n[env]\nA = \"1\"\n").unwrap();
    let (_, width, asked) = start(&t, &main, ZENDO, Some("y\n"));
    assert!(
        asked.contains(&format!(
            "zendo.toml of {} sets width, env. Use these settings? [y/n/never]",
            main.display()
        )),
        "{asked}"
    );
    assert_eq!(width, Some(90));
    let (_, width, asked) = start(&t, &main, ZENDO, Some(""));
    assert_eq!(
        (width, asked.as_str()),
        (Some(90), ""),
        "the record of the content: no question"
    );
    std_fs::write(main.join("zendo.toml"), "width = 95\n").unwrap();
    let (_, width, asked) = start(&t, &main, ZENDO, Some("never\n"));
    assert!(
        asked.contains("[y/n/never]"),
        "a new content asks again: {asked}"
    );
    assert_eq!(width, None);
    let (_, width, asked) = start(&t, &main, ZENDO, Some(""));
    assert_eq!((width, asked.as_str()), (None, ""), "never asks no more");
    let records = UserConfig::load_from(&config(&t)).repo_consents;
    assert_eq!(
        records.len(),
        1,
        "the answer replaces the record of the user for the folder: {records:?}"
    );
}

// REPO-5: any other answer goes on without the file, saves nothing, and the next start asks again.
#[test]
fn another_answer_goes_on_without_the_file() {
    let (t, main) = fresh("no");
    std_fs::write(config(&t), trust(&t)).unwrap();
    std_fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    for answer in ["n\n", "\n", "maybe\n"] {
        let (_, width, asked) = start(&t, &main, ZENDO, Some(answer));
        assert_eq!(
            (width, asked.contains("[y/n/never]")),
            (None, true),
            "{answer:?}"
        );
        assert_eq!(std_fs::read_to_string(config(&t)).unwrap(), trust(&t));
    }
}

// REPO-11: without a terminal, zendo and doctor go on without the repository file and name it.
#[test]
fn no_terminal_goes_without_the_repository_file() {
    let (t, main) = fresh("no-terminal");
    std_fs::write(config(&t), trust(&t)).unwrap();
    std_fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    for cmd in [ZENDO, DOCTOR] {
        let (env, width, _) = start(&t, &main, cmd, None);
        assert_eq!(width, None);
        let said = env
            .problems
            .iter()
            .find(|p| p.contains(&main.join("zendo.toml").display().to_string()))
            .cloned()
            .unwrap_or_default();
        assert!(
            said.contains("terminal") && said.contains("without it"),
            "{:?}",
            env.problems
        );
    }
    assert_eq!(std_fs::read_to_string(config(&t)).unwrap(), trust(&t));
}

// REPO-14, CMD-14: `an answer without a record counts for the run`: `zendo doctor` without `--fix`,
// and a config that zendo cannot write the record into, keep no record, and the answer `y` counts
// for that run.
#[test]
fn an_answer_without_a_record_counts_for_the_run() {
    let (t, main) = fresh("this-run");
    std_fs::write(config(&t), trust(&t)).unwrap();
    std_fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    let (env, width, said) = start(&t, &main, DOCTOR, Some("y\n"));
    assert_eq!(
        (width, env.repo.map(|r| r.allowed)),
        (Some(90), Some(vec![hash(b"width = 90\n")]))
    );
    assert!(said.contains("counts for this run only"), "{said}");
    assert_eq!(
        std_fs::read_to_string(config(&t)).unwrap(),
        trust(&t),
        "doctor writes no file"
    );
    // A list in a form that zendo does not write: the config stays.
    let odd = format!("{}repo_consents = 5\n", trust(&t));
    std_fs::write(config(&t), &odd).unwrap();
    let (_, width, said) = start(&t, &main, ZENDO, Some("y\n"));
    assert_eq!(width, Some(90));
    assert!(said.contains("counts for this run only"), "{said}");
    assert_eq!(std_fs::read_to_string(config(&t)).unwrap(), odd);
}

// REPO-5: the record of a new consent replaces the record of the user for the folder, and changes
// no other line of the config: its comments, the records of other users and of other folders stay.
#[test]
fn a_new_consent_keeps_the_other_lines() {
    let (t, main) = fresh("keeps");
    std_fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    let mine = format!(
        "  {{ dir = \"{}\", hash = \"sha256:old\", user = \"u\", answer = \"y\" }},  # old\n",
        main.display()
    );
    // A comment on a line of its own after the replaced record stays (FAIL-3).
    let theirs = format!(
        "  # about theirs\n  {{ dir = \"{}\", hash = \"sha256:x\", user = \"v\", answer = \"y\" }},  # theirs\n",
        main.display()
    );
    let other =
        "  { dir = \"/elsewhere\", hash = \"sha256:y\", user = \"u\", answer = \"never\" },\n";
    let before = format!(
        "# my config\nsound = true  # the bell\n{}repo_consents = [\n{mine}{theirs}{other}]\n\n# the keys\n[keys.read]\nask = [\"alt-a\"]\n",
        trust(&t)
    );
    std_fs::write(config(&t), &before).unwrap();
    let (_, width, _) = start(&t, &main, ZENDO, Some("y\n"));
    assert_eq!(width, Some(90));
    let after = std_fs::read_to_string(config(&t)).unwrap();
    for line in before.lines().filter(|l| !l.contains("sha256:old")) {
        assert!(after.lines().any(|a| a == line), "{line:?} stays:\n{after}");
    }
    assert!(
        !after.contains("sha256:old") && after.contains(&hash(b"width = 90\n")),
        "{after}"
    );
    assert_eq!(
        UserConfig::load_from(&config(&t)).repo_consents.len(),
        3,
        "{after}"
    );
}

// REPO-5: a list of tables `[[repo_consents]]` gets the record as a table of its own; the other
// tables and their comments stay.
#[test]
fn a_new_consent_goes_into_a_list_of_tables() {
    let (t, main) = fresh("tables");
    std_fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    let before = format!(
        "{}\n# theirs\n[[repo_consents]]\ndir = \"{}\"\nhash = \"sha256:x\"\nuser = \"v\"\nanswer = \"y\"\n",
        trust(&t),
        main.display()
    );
    std_fs::write(config(&t), &before).unwrap();
    let (_, width, _) = start(&t, &main, ZENDO, Some("y\n"));
    let after = std_fs::read_to_string(config(&t)).unwrap();
    assert!(width == Some(90) && after.starts_with(&before), "{after}");
    assert_eq!(
        UserConfig::load_from(&config(&t)).repo_consents.len(),
        2,
        "{after}"
    );
}

// REPO-5, REPO-8: the question names only the settings that zendo uses from a repository file, and
// counts the others; no control char of the file or of the folder reaches the terminal, so a key
// cannot hide what the file sets or act on the terminal.
#[test]
fn the_question_names_only_settings_that_zendo_uses() {
    let (t, _) = fresh("question-text");
    let main = t.join("ma\u{1b}[8min");
    test_folder::tests::make_repo(&main);
    std_fs::write(config(&t), trust(&t)).unwrap();
    std_fs::write(main.join("zendo.toml"), "\"\\u001b]52;c;aGk=\\u0007\" = 1\n\"x\\rY\" = 2\nnotes = false\nagent = \"a\"\n[env]\nA = \"1\"\n").unwrap();
    let (_, _, asked) = start(&t, &main, ZENDO, Some("n\n"));
    assert!(!asked.contains(['\u{1b}', '\r', '\u{7}']), "{asked:?}");
    assert!(
        asked.contains("sets agent, env, and 3 settings that zendo does not use"),
        "{asked:?}"
    );
}

/// The config `text` with the line ends `nl`, a byte order mark at its start with `bom`, and no
/// line end at its end with `open`.
fn shaped(text: &str, nl: &str, bom: bool, open: bool) -> String {
    let text = text.replace('\n', nl);
    let text = if open {
        text.trim_end_matches(nl).to_string()
    } else {
        text
    };
    if bom { format!("\u{feff}{text}") } else { text }
}

// REPO-5: a config with CRLF line ends, a byte order mark, or no line end after its last line takes
// the record, with or without an older record to replace, and keeps its form: the next start asks
// nothing.
#[test]
fn a_consent_keeps_the_form_of_the_config() {
    let (t, main) = fresh("form");
    std_fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    let older = format!(
        "repo_consents = [{{ dir = \"{}\", hash = \"sha256:old\", user = \"u\", answer = \"y\" }}]\n",
        main.display()
    );
    for (nl, bom, open) in [
        ("\r\n", false, false),
        ("\n", true, false),
        ("\n", false, true),
        ("\r\n", true, true),
    ] {
        for old in ["", older.as_str()] {
            let before = shaped(
                &format!("# mine\n{}{old}sound = true", trust(&t)),
                nl,
                bom,
                open,
            );
            std_fs::write(config(&t), &before).unwrap();
            let (_, width, asked) = start(&t, &main, ZENDO, Some("y\n"));
            let after = std_fs::read_to_string(config(&t)).unwrap();
            assert_eq!(
                (width, asked.contains("counts for this run only")),
                (Some(90), false),
                "{before:?}: {asked}"
            );
            assert_eq!(
                (
                    after.starts_with('\u{feff}'),
                    after.contains("\r\n"),
                    after.contains("sha256:old")
                ),
                (bom, nl == "\r\n", false),
                "{after:?}"
            );
            assert!(
                after
                    .lines()
                    .any(|l| l.trim_end_matches('\r') == "sound = true"),
                "{after:?}"
            );
            assert_eq!(
                after.ends_with('\n'),
                before.ends_with('\n'),
                "the last line keeps its form: {after:?}"
            );
            let (_, width, asked) = start(&t, &main, ZENDO, Some(""));
            assert_eq!((width, asked.as_str()), (Some(90), ""), "{after:?}");
        }
    }
}

// REPO-5, REPO-6: the answer replaces the record of the user for the folder also when the record
// names it with `~` or through a link, as the reading of the records does.
#[test]
fn a_consent_replaces_the_record_of_a_linked_folder() {
    let (t, main) = fresh("linked");
    std_fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    unix_fs::symlink(&main, t.join("home/app")).unwrap();
    std_fs::write(config(&t), format!("{}repo_consents = [{{ dir = \"~/app\", hash = \"sha256:old\", user = \"u\", answer = \"y\" }}]\n", trust(&t))).unwrap();
    let (_, width, _) = start(&t, &main, ZENDO, Some("y\n"));
    let after = std_fs::read_to_string(config(&t)).unwrap();
    assert_eq!(
        (
            width,
            after.contains("sha256:old"),
            UserConfig::load_from(&config(&t)).repo_consents.len()
        ),
        (Some(90), false, 1),
        "{after}"
    );
}

// REPO-5: in a config whose first table has a comment above it, the new list goes above that
// comment and below the head of the file; a folder with quotes in its name is written so that zendo
// reads it back.
#[test]
fn a_new_list_keeps_the_comment_of_the_first_table() {
    let (t, _) = fresh("first-table");
    let main = t.join("o'ne\"two");
    test_folder::tests::make_repo(&main);
    std_fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    let before = format!(
        "# my head\n\n# the trust\n[[trusted_dirs]]\ndir = \"{}\"\nuser = \"u\"\n",
        t.display()
    );
    std_fs::write(config(&t), &before).unwrap();
    let (_, width, asked) = start(&t, &main, ZENDO, Some("y\n"));
    let after = std_fs::read_to_string(config(&t)).unwrap();
    assert_eq!(
        (width, asked.contains("counts for this run only")),
        (Some(90), false),
        "{asked}"
    );
    let (head, list, table) = (
        after.find("# my head"),
        after.find("repo_consents"),
        after.find("# the trust\n[[trusted_dirs]]"),
    );
    assert!(head < list && list < table && table.is_some(), "{after}");
    let (_, width, asked) = start(&t, &main, ZENDO, Some(""));
    assert_eq!(
        (width, asked.as_str()),
        (Some(90), ""),
        "zendo reads the record back: {after}"
    );
}

// A3R-32, REPO-14: while a second zendo holds the config, zendo names it before the question, and
// the answer counts for this run.
#[test]
fn the_held_config_is_named_before_the_question() {
    let (t, main) = fresh("held");
    std_fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    std_fs::write(config(&t), trust(&t)).unwrap();
    let locks = t.join("locks");
    let _ = UserConfig::read_in(&locks, &config(&t));
    let held = atomic::lock(&locks, &config(&t)).unwrap();
    std_fs::write(config(&t).with_file_name("config.toml~~"), trust(&t)).unwrap();
    std_fs::write(config(&t), "tru").unwrap();
    let (_, width, said) = start(&t, &main, ZENDO, Some("y\n"));
    drop(held);
    let (named, asked) = (
        said.find("a second zendo holds its lock"),
        said.find("[y/n/never]"),
    );
    assert!(named.is_some() && named < asked, "{said}");
    assert_eq!(
        (width, said.contains("counts for this run only")),
        (Some(90), true),
        "{said}"
    );
}

// REPO-5, TRUST-2: no question about the repository file in a folder that the user does not trust,
// with `ignore_repo = true`, with a record `never`, or for a file that zendo does not read.
#[test]
fn no_question_without_a_file_to_use() {
    let (t, main) = fresh("no-question");
    std_fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    std_fs::write(config(&t), "").unwrap();
    let (path, locks, home) = (config(&t), t.join("locks"), t.join("home"));
    let who = Owner {
        config: &path,
        locks: &locks,
        home: Some(&home),
        user: Some("u"),
    };
    let (mut input, mut out) = ("n\ny\n".as_bytes(), Vec::new());
    let refused = run_env(
        &UserConfig::default(),
        who,
        &main,
        None,
        DOCTOR,
        Some(Terminal {
            input: &mut input,
            out: &mut out,
        }),
    );
    let said = String::from_utf8(out).unwrap();
    assert!(refused.is_err() && !said.contains("[y/n/never]"), "{said}");
    let never = format!(
        "{}repo_consents = [{{ dir = \"{}\", user = \"u\", answer = \"never\" }}]\n",
        trust(&t),
        main.display()
    );
    for text in [format!("{}ignore_repo = true\n", trust(&t)), never] {
        std_fs::write(config(&t), &text).unwrap();
        let (_, width, asked) = start(&t, &main, ZENDO, Some("y\n"));
        assert_eq!((width, asked.as_str()), (None, ""), "{text}");
    }
    std_fs::write(config(&t), trust(&t)).unwrap();
    std_fs::remove_file(main.join("zendo.toml")).unwrap();
    std_fs::create_dir_all(main.join("zendo.toml")).unwrap();
    let (env, width, asked) = start(&t, &main, ZENDO, Some("y\n"));
    assert_eq!((width, asked.as_str()), (None, ""));
    // FAIL-1: the start names the file that zendo does not read, one time.
    assert_eq!(
        env.problems
            .iter()
            .filter(|p| p.contains("it is no file"))
            .count(),
        1,
        "{:?}",
        env.problems
    );
    let problems = load_in(&locks, &path, &env.sources()).problems;
    assert!(
        problems
            .iter()
            .any(|(_, p)| p.error.contains("it is no file")),
        "doctor names it: {problems:?}"
    );
}

// REPO-14, CMD-14: the answer `never` of `zendo doctor` without `--fix` counts for that run only.
#[test]
fn never_in_doctor_counts_for_the_run() {
    let (t, main) = fresh("never-doctor");
    std_fs::write(main.join("zendo.toml"), "width = 90\n").unwrap();
    std_fs::write(config(&t), trust(&t)).unwrap();
    let (_, width, said) = start(&t, &main, DOCTOR, Some("never\n"));
    assert_eq!(
        (width, said.contains("counts for this run only")),
        (None, true),
        "{said}"
    );
    assert_eq!(std_fs::read_to_string(config(&t)).unwrap(), trust(&t));
    let (_, _, asked) = start(&t, &main, ZENDO, Some("n\n"));
    assert!(
        asked.contains("[y/n/never]"),
        "the next start asks again: {asked}"
    );
}

// REPO-5: the question shows a format char of a name or a path, as a right-to-left override, as an
// escape, so that it cannot turn the question around.
#[test]
fn the_question_escapes_format_chars() {
    assert_eq!(
        super::plain("a\u{202e}b\u{200b}c\u{2066}d"),
        "a\\u{202e}b\\u{200b}c\\u{2066}d"
    );
    assert_eq!(super::plain("env, agent"), "env, agent");
}
