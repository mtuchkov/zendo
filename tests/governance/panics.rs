//! ADR 0044, FAIL-9: a panic ends zendo, so no code of `src` catches a panic, takes the data of
//! a lock that a panic poisoned, goes on when a lock is poisoned, or goes on when a thread ended
//! by a panic. The check has no list of exceptions. A test file of `src` (`*_tests.rs`) may catch
//! the panic that it makes.
//!
//! The check reads the code with no comment and no white space, so a call over several lines is
//! one text.

use regex::Regex;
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

/// The code of `text` as one line: no comment of a line or of a block, and no white space.
fn code(text: &str) -> String {
    let blocks = Regex::new(r"(?s)/\*.*?\*/").unwrap();
    blocks
        .replace_all(text, "")
        .lines()
        .map(|line| line.split("//").next().unwrap_or_default())
        .flat_map(str::chars)
        .filter(|c| !c.is_whitespace())
        .collect()
}

/// The forms that catch a panic.
const CATCHES: [&str; 1] = ["catch_unwind"];

/// The forms that go on with a lock that a panic poisoned, or with a thread that ended by a
/// panic. `lock`, `read` and `write` are the locks of a `Mutex` and of a `RwLock`; a
/// `Poisoned(_)` arm that takes no data is the way back of the terminal, which must not panic.
const GOES_ON: [&str; 11] = [
    r"PoisonError",
    r"is_poisoned",
    r"clear_poison",
    r"Poisoned\([^_)]",
    r"\.(lock|read|write)\(\)\.(ok|map|map_or|map_or_else|unwrap_or|unwrap_or_else|unwrap_or_default|is_ok|is_err|into_iter|iter)\(",
    r"(Ok|Err)\([^=;{}]*\)=[^=;{}]*\.(lock|read|write)\(\)(else)?\{",
    r"(Ok|Err)\([^=;{}]*\)=[^=;{}]*\.(lock|read|write)\(\)else",
    r"match[^;{}]*\.(lock|read|write)\(\)\{",
    r"\.join\(\)\.(ok|map|map_or|unwrap_or|unwrap_or_else|unwrap_or_default|is_ok|is_err)\(",
    r"(Ok|Err)\([^=;{}]*\)=[^=;{}]*\.join\(\)",
    r"match[^;{}]*\.join\(\)\{",
];

/// The forms of `forms` in the code `text`, each with the text that it found.
fn found_in(text: &str, forms: &[&str]) -> Vec<String> {
    let code = code(text);
    forms
        .iter()
        .flat_map(|form| {
            let form = Regex::new(form).unwrap();
            form.find_iter(&code)
                .map(|found| found.as_str().to_string())
                .collect::<Vec<_>>()
        })
        .collect()
}

/// The places of the code of `src` that is not a test with one of `forms`.
fn places(forms: &[&str]) -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut all = Vec::new();
    files(&root.join("src"), &mut all);
    all.sort();
    all.iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .filter(|p| !p.to_string_lossy().ends_with("_tests.rs"))
        .flat_map(|p| {
            let name = p.strip_prefix(root).unwrap().display().to_string();
            found_in(&fs::read_to_string(p).unwrap(), forms)
                .into_iter()
                .map(move |found| format!("{name}: {found}"))
        })
        .collect()
}

// FAIL-9, ADR 0044: the hook of the panic ends the program; nothing catches a panic and goes on.
#[test]
fn no_code_catches_a_panic() {
    let found = places(&CATCHES);
    assert!(
        found.is_empty(),
        "a panic ends zendo (FAIL-9); these places catch one:\n{}",
        found.join("\n")
    );
}

// ADR 0044: a lock that a panic poisoned panics at its next use, and so does the join of a thread
// that ended by a panic: no code goes on with either.
#[test]
fn no_code_goes_on_after_a_panic_of_another_thread() {
    let found = places(&GOES_ON);
    assert!(
        found.is_empty(),
        "a poisoned lock and a thread that panicked end zendo (ADR 0044); these places go on:\n{}",
        found.join("\n")
    );
}

// The check finds each form that it names, over several lines too, and takes a comment for no
// code.
#[test]
fn the_check_finds_each_form_and_skips_comments() {
    let goes_on = [
        "m.lock().unwrap_or_else(PoisonError::into_inner)",
        "m.lock().unwrap_or_else(|e| e.into_inner())",
        "m\n    .lock()\n    .ok()",
        "m.lock().map(|t| *t).unwrap_or(0)",
        "if let Ok(mut t) = last.lock() {",
        "let Ok(t) = last.lock() else { return };",
        "match m.lock() {",
        "if m.is_poisoned() {",
        "m.clear_poison()",
        "Err(TryLockError::Poisoned(guard)) => guard.into_inner(),",
        "engine.read().ok()",
        "if let Ok(mut e) = engine.write() {",
        "reader.join().unwrap_or_default()",
        "thread.join().ok()",
        "if let Err(panic) = worker.join() {",
        "match thread.join() {",
    ];
    for text in goes_on {
        assert!(!found_in(text, &GOES_ON).is_empty(), "not found: {text}");
    }
    assert!(!found_in("panic::catch_unwind(work)", &CATCHES).is_empty());
    let fine = [
        "// m.lock().ok() in a comment\nlet a = 1; // catch_unwind\n/* PoisonError\n */",
        "m.lock().unwrap().push(1)",
        "Err(TryLockError::Poisoned(_)) => return None,",
        "let _ = worker.join();",
        "thread.join().expect(\"the thread panicked\")",
        "match self.lock.try_lock() {",
        "file.read_to_string(&mut text).ok()",
    ];
    for text in fine {
        let found = found_in(text, &GOES_ON);
        assert!(found.is_empty(), "{text}: {found:?}");
        assert!(found_in(text, &CATCHES).is_empty(), "{text}");
    }
}
