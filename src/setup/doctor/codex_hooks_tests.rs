use super::*;

/// A Codex home of its own for a test, with a folder of locks; an earlier run leaves nothing.
fn home(name: &str) -> (PathBuf, BTreeMap<String, String>) {
    let d = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-doctor-codex-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("codex")).unwrap();
    std::fs::create_dir_all(d.join("locks")).unwrap();
    let env = BTreeMap::from([("CODEX_HOME".to_string(), d.join("codex").display().to_string())]);
    (d, env)
}

// CODEXCLI-9: doctor reports whether the Codex config trusts the hooks of zendo, and changes no file
// (CMD-14).
#[test]
fn doctor_reports_the_trust_of_the_hooks() {
    let (d, env) = home("report");
    let mut o = Out::new();
    codex_hooks(&env, &d.join("locks"), Fix::No, &mut o);
    assert!(o.text().contains("Codex does not trust the hooks of zendo"), "{}", o.text());
    assert!(!d.join("codex/config.toml").exists(), "no file changes");
    crate::setup::codex_trust::record(&d.join("locks"), &d.join("codex/config.toml")).unwrap();
    let mut o = Out::new();
    codex_hooks(&env, &d.join("locks"), Fix::No, &mut o);
    assert!(o.text().contains("Codex trusts the hooks of zendo"), "{}", o.text());
}

// CODEXCLI-10: in a terminal, `--fix` asks, and records the trust when the user agrees; a no records
// nothing.
#[test]
fn fix_asks_and_records_the_trust() {
    let (d, env) = home("fix");
    let config = d.join("codex/config.toml");
    let mut o = Out::new();
    codex_hooks(&env, &d.join("locks"), Fix::Ask(&mut || false), &mut o);
    assert!(!crate::setup::codex_trust::is_trusted(&config));
    let mut asked = 0;
    let mut o = Out::new();
    codex_hooks(&env, &d.join("locks"), Fix::Ask(&mut || { asked += 1; true }), &mut o);
    assert_eq!(asked, 1);
    assert!(crate::setup::codex_trust::is_trusted(&config), "{}", o.text());
    assert!(o.text().contains("recorded"), "{}", o.text());
}

// CODEXCLI-11: when no one can answer, `--fix` skips the record and names the command.
#[test]
fn fix_without_a_terminal_skips_the_record() {
    let (d, env) = home("skip");
    let mut o = Out::new();
    codex_hooks(&env, &d.join("locks"), Fix::NoTerminal, &mut o);
    assert!(!d.join("codex/config.toml").exists());
    assert!(o.text().contains("zendo doctor --fix"), "{}", o.text());
}

// CODEXCLI-9: without a Codex home, doctor says nothing of Codex.
#[test]
fn no_codex_no_line() {
    let (d, mut env) = home("none");
    env.insert("CODEX_HOME".into(), d.join("missing").display().to_string());
    let mut o = Out::new();
    codex_hooks(&env, &d.join("locks"), Fix::No, &mut o);
    assert!(o.text().is_empty(), "{}", o.text());
}
