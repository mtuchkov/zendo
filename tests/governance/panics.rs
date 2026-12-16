//! ADR 0044, FAIL-9: a panic ends zendo, so no code of `src` catches a panic, takes the data of
//! a lock that a panic poisoned, goes on when a lock is poisoned, or goes on when a thread ended
//! by a panic, or sets a hook of a panic that does not call the hook of the end. The check has
//! no list of exceptions. A test file of `src` (`*_tests.rs`) may catch the panic that it makes.
//!
//! The check reads the code with no comment and no white space, so a call over several lines is
//! one text.

use regex::{Captures, Regex};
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

/// The code of `text` as one line: an empty string for each string and each character, no
/// comment of a line or of a block, and no white space. One pass from the left takes each token
/// where it starts: a quote in a comment opens no string, the end of the string `"user"` opens no
/// raw string, and `"src/**/*.rs"` opens no comment.
fn code(text: &str) -> String {
    let tokens = [
        r"//[^\n]*",
        r"(?s)/\*.*?\*/",
        r##"(?s)\bb?r#+".*?"#+"##,
        r#"\bb?r"[^"]*""#,
        r#"(?s)b?"(?:\\.|[^"\\])*""#,
        r"b?'(?:\\u\{[0-9a-fA-F]+\}|\\.|[^'\\])'",
    ];
    let token = Regex::new(&tokens.map(|t| format!("(?:{t})")).join("|")).unwrap();
    let code = token.replace_all(text, |found: &Captures| {
        let comment = found[0].starts_with("//") || found[0].starts_with("/*");
        if comment { "" } else { "\"\"" }.to_string()
    });
    code.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The forms that catch a panic.
const CATCHES: [&str; 1] = ["catch_unwind"];

/// The methods of a result that go on with its error.
const ON: &str = "ok|err|map|map_err|map_or|map_or_else|and_then|or_else|is_ok|is_err|is_ok_and|is_err_and|unwrap_or|unwrap_or_else|unwrap_or_default|into_iter|iter|iter_mut";

/// The forms that go on with a lock that a panic poisoned, or with a thread that ended by a
/// panic; `ON` stands for the methods above, and `LOCK` for `lock`, and for `read` and `write`
/// too in a file that names a `RwLock`: in another file they are the read and the write of a
/// file; `INNER` stands for `into_inner` and `get_mut` in a file that names a `Mutex`. A
/// `Poisoned(_)` arm that takes no data is the way back of the terminal, which must not
/// panic. Not found: a result that is bound to a name with no `_` at its start, a `try_lock`,
/// which is the lock of a file too, and the result of a task of tokio (`task.await`).
const GOES_ON: [&str; 21] = [
    r"PoisonError",
    r"is_poisoned",
    r"clear_poison",
    r"Poisoned\((?:[^_]|_[^)])",
    r"unwrap_or_else\(\|\w+\|\w+\.into_inner\(\)\)",
    r"\.(LOCK)\(\)\.(ON)\(",
    r"Mutex::lock\(|RwLock::(read|write)\(",
    r"matches!\([^;{}]*\.(LOCK)\(\),",
    r"(Ok|Err)\([^=;{}]*\)=[^=;{}]*\.(LOCK)\(\)(else)?\{",
    r"(Ok|Err)\([^=;{}]*\)=[^=;{}]*\.(LOCK)\(\)else",
    r"match[^;{}]*\.(LOCK)\(\)\{",
    r"\.wait_(while|timeout|timeout_while)\([^;{}]*\)\.(ON)\(",
    r"\.wait\([^();{}]+\)\.(ok|err|is_ok|is_err|map_err)\(",
    r"(Ok|Err)\([^=;{}]*\)=[^=;{}]*\.wait(_while|_timeout|_timeout_while)?\([^();{}]+",
    r"\.(INNER)\(\)\.(ON)\(",
    r"\.join\(\)\.(ON)\(",
    r"(Ok|Err)\([^=;{}]*\)=[^=;{}]*\.join\(\)",
    r"match[^;{}]*\.join\(\)\{",
    r"matches!\([^;{}]*\.join\(\),",
    r"(let_\w*=|drop\()[^=;{}]*\.join\(\)[;)]",
    r"[;{}]_=[^=;{}]*\.join\(\);",
];

/// The forms of `forms` in the code `text`, each with the text that it found.
fn found_in(text: &str, forms: &[&str]) -> Vec<String> {
    let code = code(text);
    forms
        .iter()
        .flat_map(|form| {
            let locks = if code.contains("RwLock") {
                "lock|read|write"
            } else {
                "lock"
            };
            let inner = if code.contains("Mutex") {
                "into_inner|get_mut"
            } else {
                "no_mutex_here"
            };
            let form = form
                .replace("INNER", inner)
                .replace("ON", ON)
                .replace("LOCK", locks);
            let form = Regex::new(&form).unwrap();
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
        "a poisoned lock and a thread that panicked end zendo (ADR 0044); these places go on \
         (use `unwrap()` or `expect(..)`; a `read()` or a `write()` that is no lock needs `?` or a \
         name that says so):\n{}",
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
        "let engine: RwLock<u8>; engine.read().ok()",
        "let engine: RwLock<u8>; if let Ok(mut e) = engine.write() {",
        "reader.join().unwrap_or_default()",
        "thread.join().ok()",
        "if let Err(panic) = worker.join() {",
        "match thread.join() {",
        "let _ = worker.join();",
        "drop(t.join());",
        "m.lock().map_err(|_| 1)",
        "m.lock().is_ok_and(|g| *g)",
        "changed.wait(state).unwrap_or_else(|e| e.into_inner())",
        "changed.wait_timeout(state, limit).ok()",
        "drop(changed.wait_timeout_while(state, limit, |s| s.busy).map(drop))",
        "Err(TryLockError::Poisoned(_guard)) => _guard.into_inner(),",
        "let glob = \"src/**/*.rs\";\nm.lock().ok();\nlet end = \"*/\";",
        "let who = \"user\"; m.lock().ok(); let b = \"x\";",
        "let nl = b\"\\r\"; let _ = worker.join(); let b = \"x\";",
        "// a 5\" wide pane\nm.lock().ok(); let b = \"x\";",
        "let q = '\"'; m.lock().ok(); let b = \"x\";",
        "fn f() { _ = worker.join(); }",
        "let _done = worker.join();",
        "changed.wait(state).ok()",
        "if let Ok(s) = changed.wait(state) {",
        "let Ok(g) = changed.wait_while(state, |s| s.busy) else { return };",
        "let m = Mutex::new(0); m.into_inner().unwrap_or_default()",
        "let m: Mutex<u8>; m.get_mut().unwrap_or_else(|e| e.into_inner())",
        "matches!(m.lock(), Ok(_))",
        "Mutex::lock(&m).ok()",
        "let url = \"http://x\"; m.lock().ok()",
    ];
    for text in goes_on {
        assert!(!found_in(text, &GOES_ON).is_empty(), "not found: {text}");
    }
    assert!(!found_in("panic::catch_unwind(work)", &CATCHES).is_empty());
    let hidden = "let a = \"for\"; panic::catch_unwind(work); let b = \"\";";
    assert!(!found_in(hidden, &CATCHES).is_empty(), "behind a string");
    let fine = [
        "// m.lock().ok() in a comment\nlet a = 1; // catch_unwind\n/* PoisonError\n */",
        "m.lock().unwrap().push(1)",
        "Err(TryLockError::Poisoned(_)) => return None,",
        "thread.join().expect(\"the thread panicked\")",
        "let text = \"m.lock().ok()\";",
        "state = self.changed.wait(state).unwrap();",
        "let result = disk.read().map_err(|e| e.to_string());",
        "let _ = fs::remove_file(dir.join(\"agent.log\"));",
        "drop(thread.join().expect(\"the writer panicked\"));",
        "finder.wait(timeout).map(|out| out.len())",
        "o.map(|c| c.into_inner())",
        "if let Ok(status) = child.wait() {",
        "let who = \"user\"; m.lock().unwrap(); let b = \"x\";",
        "match self.lock.try_lock() {",
        "file.read_to_string(&mut text).ok()",
    ];
    for text in fine {
        let found = found_in(text, &GOES_ON);
        assert!(found.is_empty(), "{text}: {found:?}");
        assert!(found_in(text, &CATCHES).is_empty(), "{text}");
    }
}

/// A hook of a panic that calls the hook that it took: the hook of the end, which the program
/// set first, still runs behind it.
const CHAINS: &str = r"let(\w+)=panic::take_hook\(\);panic::set_hook\(Box::new\(move\|(\w+)\|\{[^}]*\b(\w+)\((\w+)\);\}\)\);";

/// The uses of the hook of a panic in the code `text` that do not keep the hook of the end: each
/// `set_hook` and each `take_hook` outside a hook that chains (`CHAINS`, with the same names).
fn breaks_the_end(text: &str) -> usize {
    let code = code(text);
    let chains = Regex::new(CHAINS).unwrap();
    let chained = chains
        .captures_iter(&code)
        .filter(|found| found[1] == found[3] && found[2] == found[4])
        .count();
    let uses = code.matches("set_hook").count() + code.matches("take_hook").count();
    uses - 2 * chained.min(uses / 2)
}

// ADR 0044: the hook of the end is the hook of a panic of zendo, and `terminal_panic.rs` is its
// home. Any other code may only put a hook in front of it that calls it: the rule has no list.
#[test]
fn each_other_hook_of_a_panic_calls_the_hook_of_the_end() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut all = Vec::new();
    files(&root.join("src"), &mut all);
    let home = root.join("src/runtime/terminal_panic.rs");
    let breaks: Vec<_> = all
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs") && **p != home)
        .filter(|p| !p.to_string_lossy().ends_with("_tests.rs"))
        .filter(|p| breaks_the_end(&fs::read_to_string(p).unwrap()) > 0)
        .collect();
    assert!(
        breaks.is_empty(),
        "a hook of a panic that does not call the hook of the end (FAIL-9): {breaks:?}"
    );
    let chains = "let leave = panic::take_hook();\npanic::set_hook(Box::new(move |panic| {\n    off();\n    leave(panic);\n}));";
    assert_eq!(breaks_the_end(chains), 0);
    let alone = "panic::set_hook(Box::new(|_| {}));";
    let taken = "drop(panic::take_hook());";
    let other = "let leave = panic::take_hook();\npanic::set_hook(Box::new(move |panic| {\n    off(panic);\n}));";
    for text in [alone, taken, other] {
        assert!(breaks_the_end(text) > 0, "{text}");
    }
}
