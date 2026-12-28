use super::{
    Answers, CODEX_TRUST, FONT_RECIPE, PathBuf, fingerprint, mark_upgrade, take_upgrade_mark,
};
use std::io::ErrorKind;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use std::{env, fs, thread};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits::WITHIN;

fn dir(name: &str) -> PathBuf {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-answers-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

// CMD-32: an answer counts only for the state that it was about.
#[test]
fn an_answer_counts_for_its_state_only() {
    let d = dir("state");
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    let state = fingerprint(&["profile work", "env: line 3"]);
    assert_eq!(answers.get(CODEX_TRUST, &state), None);
    answers.remember(CODEX_TRUST, &state, false).unwrap();
    assert_eq!(answers.get(CODEX_TRUST, &state), Some(false));
    assert_eq!(
        answers.get(CODEX_TRUST, &fingerprint(&["profile work", "env: line 4"])),
        None,
        "another state asks again"
    );
    assert_eq!(answers.get(FONT_RECIPE, &state), None, "another question");
    answers.remember(FONT_RECIPE, &state, true).unwrap();
    assert_eq!(
        Answers::at(d.join("answers.json"), d.join("locks")).get(FONT_RECIPE, &state),
        Some(true),
        "it stays"
    );
    assert_eq!(
        answers.get(CODEX_TRUST, &state),
        Some(false),
        "the other answer stays"
    );
}

// CMD-32: without a file, or with a broken one, no answer is known; nothing remembers nothing.
#[test]
fn no_file_no_answer() {
    let d = dir("none");
    fs::write(d.join("answers.json"), "not json").unwrap();
    assert_eq!(
        Answers::at(d.join("answers.json"), d.join("locks")).get(CODEX_TRUST, "x"),
        None
    );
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

// CMD-33: a yes that did not persist leaves a mark for its question, until the question is asked
// again or its state is fine; a mark of one question leaves the others.
#[test]
fn a_yes_that_did_not_persist_leaves_a_mark() {
    let d = dir("retry");
    let answers = Answers::at(d.join("answers.json"), d.join("locks"));
    assert!(answers.retries().is_empty());
    answers.mark_retry(CODEX_TRUST).unwrap();
    answers.remember(FONT_RECIPE, "t", false).unwrap();
    assert_eq!(
        Answers::at(d.join("answers.json"), d.join("locks")).retries(),
        [CODEX_TRUST]
    );
    assert!(answers.said_no(FONT_RECIPE, "t"), "the no stays");
    answers.drop_retry(CODEX_TRUST).unwrap();
    assert!(answers.retries().is_empty());
    assert!(answers.said_no(FONT_RECIPE, "t"));
}

/// The changes of each writer of `two_writers_keep_both_changes`.
const CHANGES: usize = 20;

// CMD-32, CMD-33: two writers of the answers at the same time, as doctor and the app, or a check
// and a recipe: each change of each one stays. A writer that finds the lock held for longer than
// its tries (WRITE-17), as under a heavy load of the machine, gets `WouldBlock` and asks again, as
// zendo does at its next start (CMD-33); no change that a writer made is lost.
#[test]
fn two_writers_keep_both_changes() {
    let d = dir("two-writers");
    let path = d.join("answers.json");
    // The changes that each writer made so far: a writer is done at `CHANGES`.
    let made = [Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0))];
    let writer = |name: &'static str, me: usize| {
        let answers = Answers::at(path.clone(), d.join("locks"));
        let (mine, other) = (Arc::clone(&made[me]), Arc::clone(&made[1 - me]));
        // A `WouldBlock` comes only while the other writer holds the lock for a change of its own,
        // which ends: the change goes again while the other writer makes changes, and once more
        // when it is done, with no lock held. The test counts lost changes, not the time of a
        // lock, which the other writer can hold past the tries of one change on a loaded machine;
        // a writer that makes no change within `WITHIN` while the lock stays held fails the test
        // (AGENTS.md, Tests).
        let remember = move |i: usize| {
            let change = || answers.remember(&format!("{name}-{i}"), "s", false);
            let (mut seen, mut since) = (other.load(Ordering::SeqCst), Instant::now());
            loop {
                match change() {
                    Ok(()) => return mine.fetch_add(1, Ordering::SeqCst),
                    Err(e) if e.kind() != ErrorKind::WouldBlock => panic!("{name}-{i}: {e}"),
                    Err(_) => {}
                }
                let now = other.load(Ordering::SeqCst);
                if now == CHANGES {
                    change().unwrap_or_else(|e| panic!("{name}-{i}, alone: {e}"));
                    return mine.fetch_add(1, Ordering::SeqCst);
                }
                if now != seen {
                    (seen, since) = (now, Instant::now());
                }
                assert!(
                    since.elapsed() < WITHIN,
                    "{name}-{i}: the other writer made no change within {WITHIN:?} while it held the lock of the answers"
                );
            }
        };
        thread::spawn(move || {
            (0..CHANGES).for_each(|i| {
                remember(i);
            });
        })
    };
    let (a, b) = (writer("a", 0), writer("b", 1));
    a.join().unwrap();
    b.join().unwrap();
    let answers = Answers::at(path.clone(), d.join("locks"));
    let lost: Vec<String> = ["a", "b"]
        .iter()
        .flat_map(|n| (0..CHANGES).map(move |i| format!("{n}-{i}")))
        .filter(|q| !answers.said_no(q, "s"))
        .collect();
    assert!(lost.is_empty(), "lost: {lost:?}");
}
