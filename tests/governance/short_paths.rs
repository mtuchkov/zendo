//! The dev command of the short paths (issue #304): it rewrites each absolute path of three or
//! more names outside a `use` item (`crate::core::docs::News`, `std::fs::read`) to a short name
//! with an explicit `use` item, never a glob, and each wrap of the docs group
//! (`Msg::Docs(docs::News::Library(n))`) to the constructor of the root (`Msg::docs(n)`). It edits
//! the text by the spans of syn, so a file of `tests/unformatted-files.txt` keeps its layout, and
//! then formats each other file that it changed with the pinned rustfmt
//! (`.githooks/format-check.sh --fix`). A second run changes nothing.
//!
//! Run it with `ZENDO_REWRITE_PATHS=1 cargo test --test governance rewrite_the_paths_of_the_checkout`.
//! clippy `absolute_paths` (`clippy.toml`) holds the code to its result.

use std::collections::BTreeSet;
use std::path::Path;
use std::{env, fs, process};

mod imports;
mod items;
mod known;
mod plan;
mod scan;
mod text;
mod tokens;
mod visit;
mod wraps;

mod rewrite_tests;

pub use known::Known;
pub use wraps::arguments as macro_arguments;

/// The text of a file after the rewrite, with the number of paths that it shortened and of wraps
/// that became constructors.
pub struct Rewritten {
    pub text: String,
    pub paths: usize,
    pub wraps: usize,
}

/// The rewrite of `text`, the file of the module `module`; none when it changes nothing or does
/// not parse.
pub fn rewrite(text: &str, module: &[String], known: &Known) -> Option<Rewritten> {
    let scan = scan::Scan::of(text, module, &known.roots, &known.wraps)?;
    let (mut edits, imports) = plan::plan(&scan, known);
    let paths = edits.len();
    edits.extend(imports::edits(&scan, imports));
    edits.extend(scan.edits.iter().cloned());
    (!edits.is_empty()).then(|| Rewritten {
        text: text::apply(text, edits),
        paths,
        wraps: scan.wrapped,
    })
}

/// The `.rs` files of `dir` and of its folders, as paths from the checkout.
fn rust_files(dir: &Path, out: &mut Vec<String>) {
    for path in fs::read_dir(dir).unwrap().flatten().map(|e| e.path()) {
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path.display().to_string());
        }
    }
}

/// What the checkout gives the rewrite: its files with their text, and what it knows of them.
fn checkout() -> (Vec<(String, String)>, Known) {
    let mut paths = vec!["build.rs".to_string()];
    rust_files(Path::new("src"), &mut paths);
    rust_files(Path::new("tests"), &mut paths);
    paths.sort();
    let files: Vec<(String, String)> = paths
        .into_iter()
        .filter_map(|p| Some((p.clone(), fs::read_to_string(&p).ok()?)))
        .collect();
    let known = Known {
        roots: known::roots(&fs::read_to_string("Cargo.toml").unwrap()),
        ambiguous: known::ambiguous(&files),
        wraps: known::wraps(&fs::read_to_string("src/core/docs/wrap.rs").unwrap()),
    };
    (files, known)
}

/// The files that the rewrite formats: those that it changed and that the list of the files that
/// wait for rustfmt does not name.
pub fn to_format<'a>(changed: &'a [String], unformatted: &str) -> Vec<&'a String> {
    let listed: BTreeSet<&str> = unformatted.lines().map(str::trim).collect();
    changed
        .iter()
        .filter(|path| !listed.contains(path.as_str()))
        .collect()
}

/// `ZENDO_REWRITE_PATHS=1` asks for the rewrite of the checkout.
fn rewriting() -> bool {
    env::var("ZENDO_REWRITE_PATHS").is_ok_and(|v| v == "1")
}

// Issue #304: the dev command. With `ZENDO_REWRITE_PATHS=1` it rewrites the files of `src/`,
// `tests/` and `build.rs`, and formats each changed file that is not on the list of the files
// that wait for rustfmt; else it does nothing.
#[test]
fn rewrite_the_paths_of_the_checkout() {
    if !rewriting() {
        return;
    }
    let (files, known) = checkout();
    let loaded = known::loaded(&files);
    let (mut changed, mut paths, mut wraps) = (Vec::new(), 0, 0);
    for (path, text) in &files {
        let Some(done) = rewrite(text, &known::module_of(path, &loaded), &known) else {
            continue;
        };
        fs::write(path, &done.text).unwrap();
        (paths, wraps) = (paths + done.paths, wraps + done.wraps);
        changed.push(path.clone());
    }
    let unformatted = fs::read_to_string("tests/unformatted-files.txt").unwrap();
    for chunk in to_format(&changed, &unformatted).chunks(100) {
        let status = process::Command::new(".githooks/format-check.sh")
            .arg("--fix")
            .args(chunk)
            .status()
            .unwrap();
        assert!(status.success(), "the pinned rustfmt failed on {chunk:?}");
    }
    println!(
        "short paths: {paths} paths and {wraps} wraps in {} files",
        changed.len()
    );
}
