//! D-R1-2: the root keeps a copy of the facts that choose a receiver, and the copy follows each
//! change because each update of the docs, agent, sound and look pillars in the root goes through
//! `core/app/shown.rs`, which keeps what the pillar tells. The compiler holds the rule: each pillar
//! field of `App` is a `shown::Kept<T>`, whose inner value is private to `shown.rs`; it gives `&`
//! through `Deref`, and has no `DerefMut` and no `Default`. The one way past it is a new `Kept`:
//! this check holds that only `new.rs`, the start of the model, calls `shown::keep_pillar`, by any
//! name.

use regex::Regex;
use std::fs;
use std::path::PathBuf;

/// The files of `core/app` that may name the constructor of a kept pillar: the module that defines
/// it, and the start of the model.
const BUILDERS: [&str; 3] = ["shown.rs", "shown_kept.rs", "new.rs"];

/// The code of `text` with no comment: a name in a comment builds nothing.
fn code(text: &str) -> String {
    let comment = Regex::new(r"(?s)//[^\n]*|/\*.*?\*/").unwrap();
    comment.replace_all(text, "").into_owned()
}

/// The constructor of a kept pillar named in the code `text`, by its name: a call, a path, a `use`
/// or an alias all name it.
fn builds(text: &str) -> bool {
    let name = Regex::new(r"\bkeep_pillar\b").unwrap();
    name.is_match(&code(text))
}

/// The files of `core/app` that are no unit tests, but the builders.
fn root_files() -> Vec<PathBuf> {
    let dir = zendo_checks::at("crates/zendo-core/src/core/app");
    let entries = fs::read_dir(&dir).unwrap().flatten().map(|e| e.path());
    let code = |p: &PathBuf| {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        name.ends_with(".rs") && !name.ends_with("_tests.rs") && !BUILDERS.contains(&&*name)
    };
    entries.filter(code).collect()
}

// D-R1-2: no file of the root but the start of the model builds a kept pillar.
#[test]
fn only_the_start_builds_a_kept_pillar() {
    let files = root_files();
    assert!(files.len() > 100, "the files of the root: {}", files.len());
    let found: Vec<String> = files
        .iter()
        .filter(|p| builds(&fs::read_to_string(p).unwrap()))
        .map(|p| p.display().to_string())
        .collect();
    assert!(
        found.is_empty(),
        "kept pillars built past the start: {found:?}"
    );
}

// D-R1-2: a call, a path, a `use` and an alias of the constructor are found; a comment is not.
#[test]
fn each_name_of_the_constructor_is_found() {
    assert!(builds("app.docs = shown::keep_pillar(docs);"), "a call");
    assert!(
        builds("use crate::core::app::shown::keep_pillar as k;"),
        "an alias"
    );
    assert!(builds("let make = shown::keep_pillar::<Docs>;"), "a path");
    assert!(!builds("// shown::keep_pillar(docs)"), "a comment");
    assert!(!builds("let kept = shown::docs(app, msg);"), "another name");
}
