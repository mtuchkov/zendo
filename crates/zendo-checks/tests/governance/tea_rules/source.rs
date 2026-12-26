//! The checks of the core on its lines (ADR 0050): the model holds no handle (MODEL-2) and keeps
//! no item of a call whole outside `lsp::symbols`, the tests of the core wait for nothing (CORE-4),
//! the models outside the core are pure (A6W-8), and the core names no key but `esc` (KEYMAP-5).
//! A mark finds a path that a group of a `use` brings (issue #304), and a new name of `waits` is
//! matched across lines (`waits_renamed`).

use super::{CORE, code, code_of, lines_with, with_uses};
use std::path::PathBuf;

/// The models outside the core that stay free of IO, a clock and a handle: data and pure functions,
/// as the core. The windows of a large document and the links are used by the core; the parsers of
/// the JSON answers of the language servers (`lsp::symbols`, `answers`, `progress`, `tokens`) are
/// used by the runtime now, since the values of the servers are in `core::shared::lsp`. They stay
/// in the list: no other check scans them, and a read of the disk or a clock there would be a
/// defect of the same kind as one in the core.
const MODELS: [&str; 6] = [
    "crates/zendo-base/src/text/windows",
    "src/lsp/symbols.rs",
    "src/lsp/answers.rs",
    "src/lsp/progress.rs",
    "src/lsp/tokens.rs",
    "src/docs/link_find.rs",
];

/// Marks of IO in a line of code of a model outside the core (CORE-1): the file system, a process,
/// a thread, the network, the environment, the clipboard, and the functions of the services that
/// read or write. In base and the core, clippy and the crates hold CORE-1 (ADR 0049).
const IO: [&str; 48] = [
    "std::fs",
    "fs::",
    "File::",
    "read_to_string",
    "std::process",
    "Command::new",
    "std::thread",
    "thread::spawn",
    "tokio::",
    "std::env",
    "env::var",
    "crate::atomic",
    "notes::load",
    "load_all",
    "UserConfig::load",
    "load_from(",
    ".exists()",
    ".is_file()",
    ".is_dir()",
    "metadata(",
    "read_dir",
    "git_branch",
    "select::copy",
    "clipboard::paste",
    "paste_image(",
    "procs::list",
    "procs::stop",
    "group_exists",
    "Journal",
    "now_ms",
    "proc_alive",
    "repo_of(",
    "State::load",
    "Logs::load",
    "structure::load(",
    "notes::load_all(",
    "disk::load_structure(",
    "worktree::of(",
    "tree_git::diff",
    "agent::spawn",
    "disk::look(",
    "disk::read(",
    "search_dirs",
    "current_terminal",
    "::on_path",
    "stdout()",
    "println!",
    "try_recv",
];

/// Marks of the JSON text of a `CallItem`, which `lsp::symbols` alone makes and reads (MODEL-2): the
/// core keeps the item whole. `json_text` has no other owner, so its mark is exact. They are not in
/// `IO`: `lsp::symbols` is a model that the check of the models scans with `IO`.
const CALL_ITEM_JSON: [&str; 2] = ["CallItem::new(", ".json_text()"];

/// Reads of a clock (CORE-1, MSG-3).
const CLOCK: [&str; 7] = [
    "Instant::now",
    "Local::now",
    "SystemTime::now",
    "Utc::now",
    ".elapsed()",
    "::elapsed(",
    "At::default()",
];

/// Types that hold a channel, a thread, a process or shared memory of another thread (MODEL-2).
const HANDLES: [&str; 12] = [
    "Receiver",
    "Sender<",
    "JoinHandle",
    "Arc<",
    "Mutex",
    "RwLock",
    "AtomicBool",
    "AtomicU",
    "Notify",
    "mpsc",
    "oneshot",
    "Child",
];

/// What the code of the core, its unit tests and `#[cfg(test)]` helpers too, does not name
/// (CORE-4): the waits of a test for another thread or process, `testing::waits`, also behind a
/// `use` of the module or a new name for it (`wrapped::waits_renamed`: the forms of a `use`, so
/// that a text such as "waits as it is" is no mark), a sleep, a thread, a channel and the
/// asynchronous runtime. The clock stays allowed: a test reads it for the time of its messages,
/// and times a pure function with `testing::within_three_runs_now` and `testing::over`. A bare
/// `thread::` is no mark: the core has modules named `thread`.
const TEST_WAITS: [&str; 8] = [
    "testing::waits",
    "waits::",
    "thread::sleep",
    "thread::spawn",
    "std::thread",
    "recv_timeout",
    "mpsc",
    "tokio",
];

/// The `use` forms that give `waits` a new name (CORE-4): `::waits as`, `{waits as` and
/// `, waits as`, with any white space and line breaks between their words.
pub fn waits_renamed(text: &str) -> usize {
    let renamed = regex::Regex::new(r"(::|\{|,)\s*waits\s+as\b").unwrap();
    renamed.find_iter(text).count()
}

/// No line of the core has one of `marks`, also in a group of a `use`.
fn none(what: &str, marks: &[&str]) {
    let found = lines_with(&with_uses(code(&CORE)), marks);
    let list: Vec<String> = found
        .iter()
        .map(|(path, n)| format!("{n:4} {path}"))
        .collect();
    assert!(
        found.is_empty(),
        "the code of the core {what}:\n{}",
        list.join("\n")
    );
}

// CORE-1, issue #304: a mark of IO finds a path that a group of a `use` brings, as
// `use std::{env, process};`, whose code then writes only `process::exit`.
#[test]
fn a_mark_finds_a_path_in_a_group_of_a_use() {
    let file = (
        PathBuf::from("src/core/a.rs"),
        "use std::{env, process};\nfn f() { process::exit(1); }\n".to_string(),
    );
    assert_eq!(
        lines_with(&with_uses(vec![file]), &IO),
        [("src/core/a.rs".to_string(), 2)],
        "`use std::env;` and `use std::process;`"
    );
}

// CORE-1: a core call of `structure::load` reads the disk; its mark names the function, not the
// method that it was before step 14.
#[test]
fn a_core_call_of_structure_load_is_io() {
    for call in [
        "let s = structure::load(root);",
        "let s = docs::structure::load(root);",
    ] {
        let file = (
            PathBuf::from("src/core/a.rs"),
            format!("fn f() {{ {call} }}\n"),
        );
        assert_eq!(
            lines_with(&with_uses(vec![file]), &IO),
            [("src/core/a.rs".to_string(), 1)],
            "{call}"
        );
    }
}

// MODEL-2: the JSON text of a `CallItem` is made and read by `lsp::symbols` alone; a file
// of the core that builds an item or reads its text breaks the mark. `json_text` has no other
// owner, so its mark is exact.
#[test]
fn a_core_use_of_the_json_of_a_call_item_is_found() {
    for call in [
        "let i = CallItem::new(text);",
        "let i = client::CallItem::new(text);",
        "let t = item.json_text();",
    ] {
        let file = (
            PathBuf::from("src/core/a.rs"),
            format!("fn f() {{ {call} }}\n"),
        );
        assert_eq!(
            lines_with(&with_uses(vec![file]), &CALL_ITEM_JSON),
            [("src/core/a.rs".to_string(), 1)],
            "{call}"
        );
    }
}

// MODEL-2: the code of the core does not make an item of a call and does not read its text.
#[test]
fn the_core_keeps_the_item_of_a_call_whole() {
    none("makes or reads the JSON of a call item", &CALL_ITEM_JSON);
}

// CORE-1: a core call of `notes::load_all` or `disk::load_structure` reads the disk; each has a
// mark of its own, since step 15 moved the data of both out of their IO modules.
#[test]
fn a_core_call_of_a_loader_of_the_docs_is_io() {
    for call in [
        "let n = notes::load_all(dir, locks);",
        "let n = docs::notes::load_all(dir, locks);",
        "let s = disk::load_structure(root);",
        "let s = docs::disk::load_structure(root);",
    ] {
        let file = (
            PathBuf::from("src/core/a.rs"),
            format!("fn f() {{ {call} }}\n"),
        );
        assert_eq!(
            lines_with(&with_uses(vec![file]), &IO),
            [("src/core/a.rs".to_string(), 1)],
            "{call}"
        );
    }
}

// MODEL-2: the model is data only: it holds no channel, no handle of a task, a thread or a
// process, and no memory that another thread writes.
#[test]
fn the_model_holds_no_handle() {
    none("holds a handle", &HANDLES);
}

// CORE-4: the core is tested with values only: a unit test of the core, and each test helper of
// the core, gives a model and messages with their times, and waits for no thread, no process and
// no channel.
#[test]
fn the_tests_of_the_core_wait_for_nothing() {
    let code = code_of(&CORE, true);
    assert!(
        code.iter()
            .any(|(path, _)| path.to_string_lossy().ends_with("_tests.rs")),
        "the unit tests of the core"
    );
    let mut found = lines_with(&with_uses(code.clone()), &TEST_WAITS);
    found.extend(
        code.iter()
            .map(|(path, text)| (path.display().to_string(), waits_renamed(text)))
            .filter(|(_, n)| *n > 0),
    );
    let list: Vec<String> = found
        .iter()
        .map(|(path, n)| format!("{n:4} {path}"))
        .collect();
    assert!(
        found.is_empty(),
        "a unit test of the core waits for a thread, a process or a channel:\n{}",
        list.join("\n")
    );
}

// A6b draft (windows), A6W-8: the model of the windows of a large document does no IO, reads no
// clock and holds no handle: it says which bytes to read, and the runtime reads them.
#[test]
fn the_models_outside_the_core_are_pure() {
    let found = lines_with(
        &with_uses(code(&MODELS)),
        &[&IO[..], &CLOCK, &HANDLES].concat(),
    );
    assert!(
        !code(&MODELS).is_empty() && found.is_empty(),
        "a model outside the core does IO, reads a clock or holds a handle: {found:?}"
    );
}

// KEYMAP-5: the single key that the core may name is `esc`, in the whole core. Strict: the key
// "key_literals" stays at 0 (ADR 0050).
#[test]
fn the_core_names_no_key_but_esc() {
    let keys: Vec<(PathBuf, String)> = code(&CORE)
        .into_iter()
        .map(|(path, text)| (path, text.replace("KeyCode::Esc", "")))
        .collect();
    let found = lines_with(&keys, &["KeyCode::"]);
    assert!(
        found.is_empty(),
        "`key_literals`: the core names a key: {found:?}"
    );
}

#[test]
fn a_wrapped_use_names_waits_with_a_new_name() {
    // CORE-4: rustfmt puts each name of a long `use` group on a line of its own.
    let wrapped = "use zendo_test_support::testing::{\n    other,\n    waits as w,\n};\n";
    assert_eq!(waits_renamed(wrapped), 1);
    assert_eq!(
        waits_renamed("use zendo_test_support::testing::{\n    waits\n        as w,\n};\n"),
        1
    );
    assert_eq!(
        waits_renamed(
            "use zendo_test_support::testing::{other, waits as w};\nuse zendo_test_support::testing::waits as v;\n"
        ),
        2
    );
    assert_eq!(
        waits_renamed("let text = \"it waits as it is\";\n"),
        0,
        "a text such as \"waits as it is\" is no mark"
    );
}
