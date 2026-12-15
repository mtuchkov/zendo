//! ADR 0040, Decision bullet 4, and the plan of issue #189 (PR 4.1): `tests/unformatted-files.txt`
//! lists the `.rs` files of `src/`, `tests/` and `build.rs` that do not have the format of rustfmt
//! yet. `.githooks/format-check.sh` compares the files with rustfmt in CI; this check needs no
//! rustfmt: the list is sorted as `LC_ALL=C` sorts, names each path once, and names only files
//! that exist, so a move of a listed file fails `cargo test`.

use crate::exceptions;
use crate::exceptions::LISTS;
use std::fs;
use std::path::Path;

const LIST: &str = "tests/unformatted-files.txt";

/// Whether `line` is a path that the format check reads.
fn of_the_check(line: &str) -> bool {
    let rust = (line.starts_with("src/") || line.starts_with("tests/")) && line.ends_with(".rs");
    (rust || line == "build.rs") && line.trim() == line
}

/// What is wrong with the lines of the list `text`; `exists` tells whether a path names a file.
fn problems(text: &str, exists: impl Fn(&str) -> bool) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let order = lines
        .windows(2)
        .filter(|pair| pair[0] >= pair[1])
        .map(|pair| {
            format!(
                "{} comes before {}: the list is sorted, each path once",
                pair[0], pair[1]
            )
        });
    let paths = lines
        .iter()
        .filter(|line| !of_the_check(line))
        .map(|line| format!("{line:?} is no .rs file of src/ or tests/, and not build.rs"));
    let gone = lines.iter().filter(|line| of_the_check(line) && !exists(line)).map(|line| {
        format!("{line}: no such file; a moved file gets formatted with .githooks/format-check.sh --fix, not listed")
    });
    order.chain(paths).chain(gone).collect()
}

// ADR 0040, plan of issue #189 (PR 4.1): the list is sorted, unique, and names files that exist.
#[test]
fn the_list_of_unformatted_files_is_sorted_and_names_files() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = fs::read_to_string(root.join(LIST)).unwrap_or_else(|e| panic!("{LIST}: {e}"));
    let found = problems(&text, |path| root.join(path).is_file());
    assert!(found.is_empty(), "{LIST}:\n{}", found.join("\n"));
}

// ADR 0040: the check finds a line out of order, a line twice, a line that is no path of the
// check, and a path that names no file.
#[test]
fn the_check_finds_each_fault_of_the_list() {
    let exists = |path: &str| path != "src/gone.rs";
    assert!(problems("build.rs\nsrc/a.rs\ntests/b.rs\n", exists).is_empty());
    let found = |text: &str| {
        let found = problems(text, exists);
        assert_eq!(found.len(), 1, "one fault in {text:?}: {found:#?}");
        found[0].clone()
    };
    assert!(found("src/b.rs\nsrc/a.rs\n").starts_with("src/b.rs comes before src/a.rs"));
    assert!(found("src/a.rs\nsrc/a.rs\n").starts_with("src/a.rs comes before src/a.rs"));
    assert!(found("README.md\n").starts_with("\"README.md\" is no .rs file"));
    assert!(found(" src/c.rs\n").starts_with("\" src/c.rs\" is no .rs file"));
    assert!(found("src/gone.rs\n").starts_with("src/gone.rs: no such file"));
}

// Issue #229: the list is an exception of the format check until #210 empties it: it has its item
// in [burn_down_lists] of tests/lists-baseline.toml while it is there, and no item after.
#[test]
fn the_list_is_an_exception_while_it_is_there() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let items = exceptions::all();
    let item = items
        .iter()
        .find(|e| e.table == "burn_down_lists" && e.name == LIST);
    assert_eq!(
        item.is_some(),
        root.join(LIST).is_file(),
        "{LIST} is there if and only if [burn_down_lists] of {} names it",
        LISTS
    );
}
