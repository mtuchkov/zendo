use super::{BTreeMap, Fix, Out, PathBuf, ask, codex_hooks};
use crate::setup::answers::{Answers, CODEX_TRUST};
use crate::setup::codex_trust;
use std::{env, fs};
use zendo_test_support::test_folder;

/// A Codex home of its own for a test, with a folder of locks; an earlier run leaves nothing.
fn home(name: &str) -> (PathBuf, BTreeMap<String, String>) {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-doctor-codex-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("codex")).unwrap();
    fs::create_dir_all(d.join("locks")).unwrap();
    let env = BTreeMap::from([(
        "CODEX_HOME".to_string(),
        d.join("codex").display().to_string(),
    )]);
    (d, env)
}

// CODEXCLI-9: doctor reports whether the Codex config trusts the hooks of zendo, and changes no file
// (CMD-14).
#[test]
fn doctor_reports_the_trust_of_the_hooks() {
    let (d, env) = home("report");
    let mut o = Out::new();
    codex_hooks(&env, &d.join("locks"), &Answers::none(), Fix::No, &mut o);
    assert!(
        o.text().contains("Codex does not trust the hooks of zendo"),
        "{}",
        o.text()
    );
    assert!(!d.join("codex/config.toml").exists(), "no file changes");
    codex_trust::record(&d.join("locks"), &d.join("codex/config.toml")).unwrap();
    let mut o = Out::new();
    codex_hooks(&env, &d.join("locks"), &Answers::none(), Fix::No, &mut o);
    assert!(
        o.text().contains("Codex trusts the hooks of zendo"),
        "{}",
        o.text()
    );
}

// CODEXCLI-10: in a terminal, `--fix` asks, and records the trust when the user agrees; a no records
// nothing.
#[test]
fn fix_asks_and_records_the_trust() {
    let (d, env) = home("fix");
    let config = d.join("codex/config.toml");
    let mut o = Out::new();
    codex_hooks(
        &env,
        &d.join("locks"),
        &Answers::none(),
        Fix::Ask(&mut || false),
        &mut o,
    );
    assert!(!codex_trust::is_trusted(&config));
    let mut asked = 0;
    let mut o = Out::new();
    codex_hooks(
        &env,
        &d.join("locks"),
        &Answers::none(),
        Fix::Ask(&mut || {
            asked += 1;
            true
        }),
        &mut o,
    );
    assert_eq!(asked, 1);
    assert!(codex_trust::is_trusted(&config), "{}", o.text());
    assert!(o.text().contains("recorded"), "{}", o.text());
}

// CODEXCLI-11: when no one can answer, `--fix` skips the record and names the command.
#[test]
fn fix_without_a_terminal_skips_the_record() {
    let (d, env) = home("skip");
    let mut o = Out::new();
    codex_hooks(
        &env,
        &d.join("locks"),
        &Answers::none(),
        Fix::NoTerminal,
        &mut o,
    );
    assert!(!d.join("codex/config.toml").exists());
    assert!(o.text().contains("zendo doctor --fix"), "{}", o.text());
}

// CODEXCLI-9: without a Codex home, doctor says nothing of Codex.
#[test]
fn no_codex_no_line() {
    let (d, mut env) = home("none");
    env.insert("CODEX_HOME".into(), d.join("missing").display().to_string());
    let mut o = Out::new();
    codex_hooks(&env, &d.join("locks"), &Answers::none(), Fix::No, &mut o);
    assert!(o.text().is_empty(), "{}", o.text());
}

// CMD-32: after a no, `--fix` asks again only when the hooks of zendo or the records of trust change.
#[test]
fn fix_asks_again_only_when_the_state_changes() {
    let (d, env) = home("again");
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    let config = d.join("codex/config.toml");
    fs::write(&config, "model = \"gpt\"\n").unwrap();
    let mut asked = 0;
    let mut o = Out::new();
    codex_hooks(
        &env,
        &d.join("locks"),
        &answers,
        Fix::Ask(&mut || {
            asked += 1;
            false
        }),
        &mut o,
    );
    codex_hooks(
        &env,
        &d.join("locks"),
        &answers,
        Fix::Ask(&mut || {
            asked += 1;
            false
        }),
        &mut o,
    );
    assert_eq!(asked, 1, "the same state: no second question");
    assert!(o.text().contains("asks again"), "{}", o.text());
    let other =
        "[hooks.state.\"/<session-flags>/config.toml:stop:0:0\"]\ntrusted_hash = \"sha256:1\"\n";
    fs::write(&config, other).unwrap();
    codex_hooks(
        &env,
        &d.join("locks"),
        &answers,
        Fix::Ask(&mut || {
            asked += 1;
            false
        }),
        &mut o,
    );
    assert_eq!(
        asked, 2,
        "a record of trust changed: the question comes again"
    );
}

// CMD-32: a yes is not kept: the record of trust is its memory. When the record goes, no run records
// the trust without a question, and the question comes again.
#[test]
fn a_removed_trust_is_asked_for_again() {
    let (d, env) = home("removed");
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    let config = d.join("codex/config.toml");
    fs::write(&config, "model = \"gpt\"\n").unwrap();
    let mut o = Out::new();
    codex_hooks(
        &env,
        &d.join("locks"),
        &answers,
        Fix::Ask(&mut || true),
        &mut o,
    );
    assert!(codex_trust::is_trusted(&config));
    fs::write(&config, "model = \"gpt\"\n").unwrap();
    codex_hooks(&env, &d.join("locks"), &answers, Fix::NoTerminal, &mut o);
    assert!(
        !codex_trust::is_trusted(&config),
        "no record without a question"
    );
    let mut asked = 0;
    codex_hooks(
        &env,
        &d.join("locks"),
        &answers,
        Fix::Ask(&mut || {
            asked += 1;
            false
        }),
        &mut o,
    );
    assert_eq!(asked, 1);
}

// CMD-32: a kept no goes when a check finds the hooks trusted, as after a trust in Codex; when the
// trust goes again, the question comes again.
#[test]
fn a_kept_no_goes_when_the_hooks_are_trusted() {
    let (d, env) = home("no-then-trust");
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    let config = d.join("codex/config.toml");
    fs::write(&config, "model = \"gpt\"\n").unwrap();
    let mut o = Out::new();
    codex_hooks(
        &env,
        &d.join("locks"),
        &answers,
        Fix::Ask(&mut || false),
        &mut o,
    );
    codex_trust::record(&d.join("locks"), &config).unwrap();
    codex_hooks(&env, &d.join("locks"), &answers, Fix::No, &mut o);
    fs::write(&config, "model = \"gpt\"\n").unwrap();
    let mut asked = 0;
    codex_hooks(
        &env,
        &d.join("locks"),
        &answers,
        Fix::Ask(&mut || {
            asked += 1;
            false
        }),
        &mut o,
    );
    assert_eq!(asked, 1, "the trust went: the question comes again");
}

// CMD-33: a yes whose record fails leaves a mark, so that zendo asks again at its next start; a
// check that finds the trust drops it.
#[test]
fn a_failed_record_leaves_a_mark() {
    let (d, env) = home("failed");
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    let config = d.join("codex/config.toml");
    fs::write(&config, "model = [\n").unwrap();
    let mut o = Out::new();
    codex_hooks(
        &env,
        &d.join("locks"),
        &answers,
        Fix::Ask(&mut || true),
        &mut o,
    );
    assert_eq!(answers.retries(), [CODEX_TRUST]);
    fs::write(&config, "").unwrap();
    codex_trust::record(&d.join("locks"), &config).unwrap();
    codex_hooks(&env, &d.join("locks"), &answers, Fix::No, &mut o);
    assert!(answers.retries().is_empty());
}

// CODEXCLI-10: the question of the trust goes to the output of the questions, stderr in a terminal,
// and only `y` or `yes` agrees.
#[test]
fn the_question_of_the_trust_reads_its_answer() {
    let mut out = Vec::new();
    assert!(ask(&mut "y\n".as_bytes(), &mut out));
    assert!(
        String::from_utf8(out)
            .unwrap()
            .contains("Trust the hooks of zendo in Codex?")
    );
    assert!(!ask(&mut "n\n".as_bytes(), &mut Vec::new()));
    assert!(!ask(&mut "".as_bytes(), &mut Vec::new()));
}

// CMD-33: a no in doctor is an answer to the question of a mark: the mark goes, as in the popup.
#[test]
fn a_no_drops_the_mark() {
    let (d, env) = home("no-drops");
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    answers.mark_retry(CODEX_TRUST).unwrap();
    let mut o = Out::new();
    codex_hooks(
        &env,
        &d.join("locks"),
        &answers,
        Fix::Ask(&mut || false),
        &mut o,
    );
    assert!(answers.retries().is_empty());
}
