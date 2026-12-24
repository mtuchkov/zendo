//! The texts of the end by a panic, with no hook and no process (FAIL-10, FAIL-11, FAIL-12).
use super::Crash;
use crate::setup::state;
use std::path::Path;
use std::{fs, io};
use zendo_test_support::test_folder;

fn crash() -> Crash {
    Crash {
        text: "index out of bounds".into(),
        place: "src/core/a.rs:7:3".into(),
        thread: "main".into(),
        trace: "0: zendo::a".into(),
    }
}

// FAIL-10: the message names the defect, says that the saved files are not changed and that the
// text since the last save is lost, and names the report.
#[test]
fn the_message_says_what_is_lost_and_where_the_report_is() {
    let file = Path::new("/r/.zendo/panic.log");
    let said = crash().message(true, Some((file, Ok(()))));
    for part in [
        "a defect in zendo",
        "index out of bounds",
        "src/core/a.rs:7:3",
        "are not changed",
        "since the last save is lost",
        "The report is in /r/.zendo/panic.log.",
    ] {
        assert!(said.contains(part), "{part:?} is not in {said:?}");
    }
}

// FAIL-12: a report that zendo could not write does not take the text of the panic from the
// message, and the message says why the report is missing.
#[test]
fn a_report_that_is_not_written_keeps_the_panic_in_the_message() {
    let file = Path::new("/r/.zendo/panic.log");
    let said = crash().message(false, Some((file, Err(io::Error::other("no space")))));
    assert!(
        said.contains("index out of bounds")
            && said.contains("could not write the report to /r/.zendo/panic.log: no space"),
        "{said:?}"
    );
    assert!(!said.contains("The report is in"), "{said:?}");
    // A command of zendo with no editor has no text that is not saved.
    assert!(!said.contains("since the last save"), "{said:?}");
}

// FAIL-11: the report holds the text of the panic, its place, the thread, the version and the
// trace.
#[test]
fn the_report_holds_the_panic_its_place_the_thread_the_version_and_the_trace() {
    let report = crash().report("1.2.3", "2026-12-15 10:00:00");
    for part in [
        "--- zendo 1.2.3,",
        "2026-12-15 10:00:00",
        "panic: index out of bounds",
        "place: src/core/a.rs:7:3",
        "thread: main",
        "0: zendo::a",
    ] {
        assert!(report.contains(part), "{part:?} is not in {report:?}");
    }
}

// FAIL-11: a second report goes behind the first, which stays; FAIL-12: a place that takes no
// file gives the error.
#[test]
fn a_second_report_is_added_behind_the_first() {
    let root = test_folder::temp("crash-reports");
    let log = state::panic_log(&root);
    state::add_report(&log, &crash().report("1.2.3", "first")).unwrap();
    state::add_report(&log, &crash().report("1.2.3", "second")).unwrap();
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
        state::add_report(&state::panic_log(&root.join("file")), "x").is_err(),
        "a file is no folder"
    );
    let _ = fs::remove_dir_all(root);
}
