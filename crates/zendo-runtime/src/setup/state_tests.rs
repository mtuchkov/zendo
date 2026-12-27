use super::{add_report, load, panic_log};
use std::{env, fs};
use zendo_test_support::test_folder;

// The state file keeps its format: a file of an earlier version, `state.json`, and a `db.json`
// with fields that this version does not know, read as they did; a file that does not read gives
// the state of a first start.
#[test]
fn an_old_state_file_reads_and_a_broken_one_gives_the_first_start() {
    let root =
        test_folder::own(env::temp_dir().join(format!("zendo-state-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&root);
    let dir = root.join(".zendo");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("state.json"),
        r#"{"theme":"old","session":2,"future":1}"#,
    )
    .unwrap();
    let old = load(&root);
    assert_eq!(
        (old.theme.as_str(), old.session, old.focus_dim),
        ("old", 2, true)
    );
    fs::write(dir.join("db.json"), r#"{"theme":"new","focus_dim":false}"#).unwrap();
    let new = load(&root);
    assert_eq!(
        (new.theme.as_str(), new.focus_dim),
        ("new", false),
        "db.json comes first"
    );
    fs::write(dir.join("db.json"), "{ not json").unwrap();
    let broken = load(&root);
    assert_eq!(
        (broken.theme.as_str(), broken.focus_dim, broken.show_recap),
        ("", true, true)
    );
    let _ = fs::remove_dir_all(&root);
}

/// A report of a panic in the form of the reports of the platform (FAIL-11).
fn report(at: &str) -> String {
    format!(
        "--- zendo 1.2.3, {at}\npanic: index out of bounds\nplace: src/core/a.rs:7:3\nthread: main\ntrace:\n0: zendo::a\n\n"
    )
}

// FAIL-11: a second report goes behind the first, which stays; FAIL-12: a place that takes no
// file gives the error.
#[test]
fn a_second_report_is_added_behind_the_first() {
    let root = test_folder::temp("crash-reports");
    let _ = fs::remove_dir_all(&root);
    let log = panic_log(&root);
    add_report(&log, &report("first")).unwrap();
    add_report(&log, &report("second")).unwrap();
    let text = fs::read_to_string(&log).unwrap();
    let (first, second) = (
        text.find(", first\n").unwrap(),
        text.find(", second\n").unwrap(),
    );
    assert!(
        first < second && text.matches("panic: index out of bounds").count() == 2,
        "{text:?}"
    );
    fs::write(root.join("file"), "").unwrap();
    assert!(
        add_report(&panic_log(&root.join("file")), "x").is_err(),
        "a file is no folder"
    );
    let _ = fs::remove_dir_all(root);
}
