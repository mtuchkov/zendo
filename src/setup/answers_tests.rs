use super::*;

fn dir(name: &str) -> PathBuf {
    let d = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-answers-{name}-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

// CMD-32: an answer counts only for the state that it was about.
#[test]
fn an_answer_counts_for_its_state_only() {
    let d = dir("state");
    let answers = Answers::at(d.join("answers.json"));
    let state = fingerprint(&["profile work", "env: line 3"]);
    assert_eq!(answers.get(CODEX_TRUST, &state), None);
    answers.remember(CODEX_TRUST, &state, false).unwrap();
    assert_eq!(answers.get(CODEX_TRUST, &state), Some(false));
    assert_eq!(answers.get(CODEX_TRUST, &fingerprint(&["profile work", "env: line 4"])), None, "another state asks again");
    assert_eq!(answers.get(FONT_RECIPE, &state), None, "another question");
    answers.remember(FONT_RECIPE, &state, true).unwrap();
    assert_eq!(Answers::at(d.join("answers.json")).get(FONT_RECIPE, &state), Some(true), "it stays");
    assert_eq!(answers.get(CODEX_TRUST, &state), Some(false), "the other answer stays");
}

// CMD-32: without a file, or with a broken one, no answer is known; nothing remembers nothing.
#[test]
fn no_file_no_answer() {
    let d = dir("none");
    std::fs::write(d.join("answers.json"), "not json").unwrap();
    assert_eq!(Answers::at(d.join("answers.json")).get(CODEX_TRUST, "x"), None);
    let none = Answers::none();
    none.remember(CODEX_TRUST, "x", true).unwrap();
    assert_eq!(none.get(CODEX_TRUST, "x"), None);
}

// CMD-32: the fingerprint of a state is the same for the same parts, and differs for others.
#[test]
fn a_fingerprint_follows_its_parts() {
    assert_eq!(fingerprint(&["a", "b"]), fingerprint(&["a", "b"]));
    assert_ne!(fingerprint(&["a", "b"]), fingerprint(&["ab", ""]));
}

// CMD-31: the upgrade of the top bar leaves a mark for the start of the new zendo, which takes it
// once.
#[test]
fn the_mark_of_the_upgrade_is_taken_once() {
    let d = dir("mark");
    assert!(!take_upgrade_mark(&d));
    mark_upgrade(&d).unwrap();
    assert!(take_upgrade_mark(&d));
    assert!(!take_upgrade_mark(&d), "once");
}
