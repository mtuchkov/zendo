//! The test programs of `tests/`: each top-level file is a test program of its own, so a new test
//! file goes into a module of a program; each folder with a `main.rs` is a program of the list
//! `PROGRAMS`, and each file of a program is a module of it (issue #183, plan of issue #177).

use crate::exceptions;
use crate::exceptions::LISTS;
use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::{env, fs};
use zendo_test_support::test_folder;

/// The folders of `tests/` that are a test program, with a `main.rs`. The list only grows: a new
/// program goes into it, and a folder with no `main.rs` (`common`, `snapshots`) is no program. The
/// program of the checks, `governance`, moved to its crate (ADR 0049): `crate_programs` finds it.
const PROGRAMS: [&str; 9] = [
    "chat",
    "cli_ops",
    "code_nav",
    "editor",
    "evidence",
    "find",
    "sessions_term",
    "tree_worktrees",
    "ui_panes",
];

/// The programs that stay alone, the table `alone_programs` of `tests/lists-baseline.toml`, each
/// with its reason (issue #229).
fn alone() -> BTreeSet<String> {
    exceptions::list(LISTS, "alone_programs")
        .into_iter()
        .map(|e| e.name)
        .collect()
}

/// The stems of the `.rs` files at the top of `tests/`.
fn top_level() -> BTreeSet<String> {
    let dir = tests_dir();
    fs::read_dir(zendo_checks::at(dir))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| zendo_checks::at(p).is_file() && p.extension().is_some_and(|x| x == "rs"))
        .filter_map(|p| p.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .collect()
}

/// The test programs of the crates of `crates/`, by their paths from the root: each folder of
/// their `tests/` with a `main.rs`, such as the checks (`crates/zendo-checks/tests/governance`).
fn crate_programs() -> Vec<PathBuf> {
    let programs = zendo_checks::folders("tests")
        .into_iter()
        .filter(|tests| tests != Path::new("tests"))
        .flat_map(|tests| {
            let entries = fs::read_dir(zendo_checks::at(&tests)).unwrap().flatten();
            entries.map(move |e| tests.join(e.file_name()))
        });
    programs
        .filter(|p| zendo_checks::at(p.join("main.rs")).is_file())
        .collect()
}

/// The folder `tests/` of the checkout.
fn tests_dir() -> PathBuf {
    zendo_checks::root().join("tests")
}

// AGENTS.md, Tests; issue #183: `tests/` holds at its top only the programs of `alone_programs`,
// and each of them is there.
#[test]
fn the_top_of_tests_holds_only_the_listed_files() {
    let listed = alone();
    let found = top_level();
    let new: Vec<&String> = found.difference(&listed).collect();
    let gone: Vec<&String> = listed.difference(&found).collect();
    assert!(
        new.is_empty(),
        "top-level files of tests/ that are not in [alone_programs] of tests/lists-baseline.toml: move each into a module of a program, as tests/<program>/<file>.rs: {new:?}"
    );
    assert!(
        gone.is_empty(),
        "programs of [alone_programs] of tests/lists-baseline.toml that tests/ no longer holds at its top: remove them: {gone:?}"
    );
}

/// The folders of `tests` that hold a `main.rs` and are not in `known`.
fn unknown_programs(tests: &Path, known: &[&str]) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(zendo_checks::at(tests))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| zendo_checks::at(p.join("main.rs")).is_file())
        .filter_map(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
        .filter(|name| !known.contains(&name.as_str()))
        .collect();
    found.sort();
    found
}

/// The programs of `known` that have no `main.rs` in a folder of their own in `tests`.
fn missing_programs(tests: &Path, known: &[&str]) -> Vec<String> {
    known
        .iter()
        .filter(|p| !zendo_checks::at(tests.join(p).join("main.rs")).is_file())
        .map(|p| (*p).to_string())
        .collect()
}

/// The `.rs` files of the program folder `program`, its children too, that no file of the folder
/// declares with `mod <name>;` or `#[path = "..."]`. `main.rs` is the root of the program.
fn undeclared(program: &Path) -> Vec<PathBuf> {
    let files: Vec<(PathBuf, Vec<Decl>)> = rs_files(program)
        .into_iter()
        .map(|f| {
            let decls = declarations(&f);
            (f, decls)
        })
        .collect();
    // rustc reads a file that a `#[path]` loads as a `mod.rs`: its modules are its siblings.
    let by_path: BTreeSet<PathBuf> = files
        .iter()
        .flat_map(|(_, decls)| decls.iter())
        .filter_map(|d| match d {
            Decl::Path(path) => Some(path.clone()),
            Decl::Name(_) => None,
        })
        .collect();
    let declared: BTreeSet<PathBuf> = files
        .iter()
        .flat_map(|(f, decls)| declared_by(f, decls, by_path.contains(f)))
        .collect();
    let root = program.join("main.rs");
    let mut lost: Vec<PathBuf> = files
        .into_iter()
        .map(|(f, _)| f)
        .filter(|f| *f != root && !declared.contains(f))
        .collect();
    lost.sort();
    lost
}

/// The `.rs` files of `dir` and of its child folders.
fn rs_files(dir: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(zendo_checks::at(dir)).unwrap_or_else(|e| panic!("cannot read {}: {e}; a program of PROGRAMS needs its folder tests/<program>/ with a main.rs", dir.display()));
    entries
        .flatten()
        .map(|e| e.path())
        .flat_map(|p| {
            if zendo_checks::at(&p).is_dir() {
                rs_files(&p)
            } else {
                vec![p]
            }
        })
        .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        .collect()
}

/// A module that a file declares: the file of its `#[path]`, or its name.
enum Decl {
    Path(PathBuf),
    Name(String),
}

/// The files that the declarations `decls` of `file` name: the path of a `#[path]`, or else
/// `<name>.rs` and `<name>/mod.rs` in the folder of the modules of `file`, which is the folder of
/// `file` for `main.rs`, a `mod.rs` and a file that a `#[path]` loads (`by_path`).
fn declared_by(file: &Path, decls: &[Decl], by_path: bool) -> Vec<PathBuf> {
    let dir = file.parent().unwrap();
    let root = by_path
        || file
            .file_name()
            .is_some_and(|n| n == "main.rs" || n == "mod.rs");
    let own = if root {
        dir.to_path_buf()
    } else {
        dir.join(file.file_stem().unwrap())
    };
    decls
        .iter()
        .flat_map(|d| match d {
            Decl::Path(path) => vec![path.clone()],
            Decl::Name(name) => vec![
                own.join(format!("{name}.rs")),
                own.join(name).join("mod.rs"),
            ],
        })
        .collect()
}

/// The modules that the `mod <name>;` lines of `file` declare. A `#[path = "..."]` gives its path,
/// relative to the folder of `file`, to the next `mod`; an inline `mod <name> {` takes it.
fn declarations(file: &Path) -> Vec<Decl> {
    let text = fs::read_to_string(zendo_checks::at(file)).unwrap_or_default();
    let dir = file.parent().unwrap();
    let mut pending = None;
    text.lines()
        .filter_map(|line| {
            let (paths, item) = parse_line(line);
            pending = paths
                .last()
                .map(|p| normal(&dir.join(p)))
                .or(pending.take());
            match item? {
                Item::Declared(name) => Some(
                    pending
                        .take()
                        .map_or_else(|| Decl::Name(name.to_string()), Decl::Path),
                ),
                Item::Inline => {
                    pending = None;
                    None
                }
            }
        })
        .collect()
}

/// A `mod` item of a line: a declaration `mod <name>;`, or an inline module `mod <name> {`.
enum Item<'a> {
    Declared(&'a str),
    Inline,
}

/// The paths of the `#[path]` attributes at the start of `line`, and the `mod` item after them,
/// with no comment: `mod <name>;`, `pub mod <name>;`, `pub(crate) mod <name> {` and so on.
fn parse_line(line: &str) -> (Vec<&str>, Option<Item<'_>>) {
    let mut rest = line.split_once("//").map_or(line, |(code, _)| code).trim();
    let mut paths = Vec::new();
    while let Some((attribute, after)) = rest.strip_prefix("#[").and_then(|r| r.split_once(']')) {
        let value = attribute
            .split_once('=')
            .filter(|(key, _)| key.trim() == "path")
            .map(|(_, v)| v.trim());
        paths.extend(value.and_then(|v| v.strip_prefix('"')?.strip_suffix('"')));
        rest = after.trim_start();
    }
    let visible = rest.strip_prefix("pub").map_or(rest, |r| {
        r.strip_prefix('(')
            .and_then(|r| r.split_once(')'))
            .map_or(r, |(_, after)| after)
            .trim_start()
    });
    let item = visible.strip_prefix("mod ").and_then(|r| {
        let name_end = r
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(r.len());
        let (name, tail) = r.split_at(name_end);
        match tail.trim() {
            _ if name.is_empty() => None,
            ";" => Some(Item::Declared(name)),
            t if t.starts_with('{') => Some(Item::Inline),
            _ => None,
        }
    });
    (paths, item)
}

/// `path` with each `..` taken away with the folder before it.
fn normal(path: &Path) -> PathBuf {
    path.components().fold(PathBuf::new(), |mut out, part| {
        if part == Component::ParentDir {
            out.pop();
        } else {
            out.push(part);
        }
        out
    })
}

/// A folder of its own for a fixture of the test `name`.
fn fixture(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-test-binaries-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    for (path, text) in files {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    dir
}

// Issue #183: a folder with a `main.rs` that is not in the list is found; a folder with no
// `main.rs` and a listed folder are not.
#[test]
fn an_unlisted_program_folder_is_found() {
    let dir = fixture(
        "programs",
        &[
            ("known/main.rs", ""),
            ("new/main.rs", ""),
            ("common/mod.rs", ""),
            ("top.rs", ""),
        ],
    );
    assert_eq!(unknown_programs(&dir, &["known"]), ["new"]);
}

// Issue #183: `tests/` holds no test program folder that the list `PROGRAMS` does not name.
#[test]
fn each_program_folder_of_tests_is_listed() {
    let new = unknown_programs(&tests_dir(), &PROGRAMS);
    assert!(
        new.is_empty(),
        "folders of tests/ with a main.rs that are not in PROGRAMS of crates/zendo-checks/tests/governance/test_binaries.rs: add each to PROGRAMS (the list only grows), or move its files into a module of a listed program: {new:?}"
    );
}

// Issue #183: a program of the list with no folder, or with a folder that has no `main.rs`, is
// found; a program with a `main.rs` is not.
#[test]
fn a_listed_program_with_no_main_rs_is_found() {
    let dir = fixture("missing", &[("known/main.rs", ""), ("empty/a.rs", "")]);
    assert_eq!(
        missing_programs(&dir, &["known", "empty", "gone"]),
        ["empty", "gone"]
    );
}

// Issue #183: each program of the list `PROGRAMS` has its folder in `tests/` with a `main.rs`.
#[test]
fn each_listed_program_has_a_main_rs() {
    let missing = missing_programs(&tests_dir(), &PROGRAMS);
    assert!(
        missing.is_empty(),
        "programs of PROGRAMS in crates/zendo-checks/tests/governance/test_binaries.rs with no tests/<program>/main.rs: a program needs its folder with a main.rs: {missing:?}"
    );
}

// Issue #183: a file of a program that no `mod` line and no `#[path]` declares is found, also in a
// child folder; a file that `mod`, `pub mod` or `#[path]` declares is not.
#[test]
fn an_undeclared_file_of_a_program_is_found() {
    let main = "mod a;\n#[path = \"mod.rs\"]\nmod helper;\nmod b;\n";
    let b = "#[path = \"b/c.rs\"]\nmod c;\npub mod d;\n";
    let files = [
        ("p/main.rs", main),
        ("p/a.rs", ""),
        ("p/mod.rs", ""),
        ("p/b.rs", b),
        ("p/b/c.rs", ""),
        ("p/b/d.rs", ""),
        ("p/b/lost.rs", ""),
        ("p/orphan.rs", ""),
    ];
    let dir = fixture("modules", &files);
    let found: Vec<String> = undeclared(&dir.join("p"))
        .iter()
        .map(|p| p.strip_prefix(&dir).unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(found, ["p/b/lost.rs", "p/orphan.rs"]);
}

// Issue #183: the declarations that rustc reads are seen: a `mod y;` of a file that a `#[path]`
// loads is in the folder of that file, as for a `mod.rs`; an attribute or a comment on the line of
// a `mod`, and a `#[path="..."]` with no spaces, declare; a `#[path]` before an inline module is
// not the path of the next `mod`.
#[test]
fn the_declarations_that_rustc_reads_are_seen() {
    let main = "#[path = \"core_source/paths.rs\"]\nmod paths;\n#[cfg(test)] mod x;\nmod note; // a note\n#[path=\"other.rs\"]\nmod other_name;\n#[path = \"inner\"]\nmod inner {\n}\nmod after;\n";
    let files = [
        ("p/main.rs", main),
        ("p/core_source/paths.rs", "mod y;\n"),
        ("p/core_source/y.rs", ""),
        ("p/x.rs", ""),
        ("p/note.rs", ""),
        ("p/other.rs", ""),
        ("p/after.rs", ""),
        ("p/orphan.rs", ""),
    ];
    let dir = fixture("rustc", &files);
    let found: Vec<String> = undeclared(&dir.join("p"))
        .iter()
        .map(|p| p.strip_prefix(&dir).unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(found, ["p/orphan.rs"]);
}

// Issue #183: each `.rs` file of each test program folder is a module of its program, so that its
// tests run.
#[test]
fn each_file_of_a_program_is_a_module() {
    let checkout = zendo_checks::root();
    let programs = PROGRAMS.iter().map(|p| tests_dir().join(p));
    let programs = programs.chain(crate_programs().into_iter().map(zendo_checks::at));
    assert!(
        crate_programs().contains(&PathBuf::from("crates/zendo-checks/tests/governance")),
        "the program of the checks in its crate"
    );
    let lost: Vec<String> = programs
        .flat_map(|p| undeclared(&p))
        .map(|f| f.strip_prefix(checkout).unwrap_or(&f).display().to_string())
        .collect();
    assert!(
        lost.is_empty(),
        "files of a test program that no file of the program declares, so their tests do not run: declare each with `mod <name>;` in main.rs or in its parent module, or with `#[path = \"...\"]`: {lost:?}"
    );
}
