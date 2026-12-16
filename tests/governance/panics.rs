//! ADR 0044, FAIL-9: a panic ends zendo, so no code of `src` catches a panic, and no code takes
//! the data of a lock that a panic poisoned. The check has no list of exceptions. A test file of
//! `src` (`*_tests.rs`) may catch the panic that it makes.

use std::fs;
use std::path::{Path, PathBuf};

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, out)
        } else {
            out.push(p)
        }
    }
}

/// The lines of code of `text` that have one of `words`, with their numbers: a comment is no
/// code.
fn lines_with(text: &str, words: &[&str]) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim_start().starts_with("//"))
        .filter(|(_, line)| words.iter().any(|word| line.contains(word)))
        .map(|(n, line)| (n + 1, line.trim().to_string()))
        .collect()
}

/// The places of the code of `src` that is not a test with one of `words`.
fn places(words: &[&str]) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut all = Vec::new();
    files(&root.join("src"), &mut all);
    all.sort();
    all.iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .filter(|p| !p.to_string_lossy().ends_with("_tests.rs"))
        .flat_map(|p| {
            let name = p.strip_prefix(root).unwrap().display().to_string();
            lines_with(&fs::read_to_string(p).unwrap(), words)
                .into_iter()
                .map(move |(n, line)| format!("{name}:{n}: {line}"))
        })
        .collect()
}

// FAIL-9, ADR 0044: the hook of the panic ends the program; nothing catches a panic and goes on.
#[test]
fn no_code_catches_a_panic() {
    let found = places(&["catch_unwind"]);
    assert!(
        found.is_empty(),
        "a panic ends zendo (FAIL-9); these places catch one:\n{}",
        found.join("\n")
    );
}

// ADR 0044: a lock that a panic poisoned panics at its next use. `PoisonError` and the value of
// `TryLockError::Poisoned` are the two ways to the data of such a lock.
#[test]
fn no_code_takes_the_data_of_a_poisoned_lock() {
    let found: Vec<String> = places(&["PoisonError", "Poisoned("])
        .into_iter()
        .filter(|place| !place.contains("Poisoned(_)"))
        .collect();
    assert!(
        found.is_empty(),
        "a poisoned lock panics at its next use (ADR 0044); these places take its data:\n{}",
        found.join("\n")
    );
}

// The check finds the forms that it names, and takes a comment for no code.
#[test]
fn the_check_finds_code_and_skips_comments() {
    let text = "// catch_unwind in a comment\nlet a = panic::catch_unwind(work);\nErr(TryLockError::Poisoned(guard)) => guard.into_inner(),\n";
    let found = lines_with(text, &["catch_unwind", "Poisoned("]);
    assert_eq!(
        found.iter().map(|(n, _)| *n).collect::<Vec<_>>(),
        [2, 3],
        "{found:?}"
    );
}
