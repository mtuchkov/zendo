//! zendo needs no utility (AGENTS.md, "Code"): it does its work in its own code, and it starts a
//! program only from a file of `[external_programs]` of `tests/lists-baseline.toml`. A file of
//! `src` that starts a program is there, with the programs that it names and what zendo needs them
//! for. A new program needs the approval of the user (issue #229). A unit test of a crate below the
//! runtime starts no program: a test that starts one is in the root `tests/` (ADR 0049, Tests).

use crate::exceptions;
use crate::exceptions::{Exception, LISTS};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use zendo_test_support::test_folder;

/// The files of `src` that start a program, the table `external_programs` of
/// `tests/lists-baseline.toml`: the programs that each file names as a text (`programs`), and what
/// zendo needs them for. A program without a name in the file, as the command of the agent, is in
/// the reason only. Each has its end: the date of the approval of the user (issue #229).
fn known() -> Vec<Exception> {
    exceptions::list(LISTS, "external_programs")
}

/// The calls that start a program: of the standard library and of tokio, of the terminal, of the
/// chat agent, and the helper `run` of `zendo doctor`.
const STARTS: [&str; 4] = [
    "Command::new(",
    "CommandBuilder::new(",
    "AcpAgent::from_str(",
    "run(\"",
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(zendo_checks::at(dir)).unwrap().flatten() {
        let p = e.path();
        if zendo_checks::at(&p).is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs")
            && !p.to_string_lossy().ends_with("_tests.rs")
        {
            out.push(p);
        }
    }
}

fn root() -> &'static Path {
    zendo_checks::root()
}

/// The files of `src`, from the root of the crate, that call a start of `STARTS`.
fn starters() -> Vec<String> {
    let mut files = Vec::new();
    // `src` of each crate of the workspace.
    zendo_checks::folders("src")
        .iter()
        .for_each(|src| sources(&zendo_checks::at(src), &mut files));
    let mut out: Vec<String> = files
        .iter()
        .filter(|p| {
            STARTS
                .iter()
                .any(|s| fs::read_to_string(zendo_checks::at(p)).unwrap().contains(s))
        })
        .map(|p| {
            p.strip_prefix(root())
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    out.sort();
    out
}

fn covers(known: &str, file: &str) -> bool {
    if known.ends_with('/') {
        file.starts_with(known)
    } else {
        file == known
    }
}

/// The programs that `text` names as a text where it starts one: `Command::new("git")`,
/// `run("npm", …)`, and a row of a table of programs, `("xclip", &[…])`; also with line breaks
/// after `(` and after the name, as rustfmt writes a long call or row.
fn named(text: &str) -> BTreeSet<String> {
    let text = regex::Regex::new(r#"\(\s+""#)
        .unwrap()
        .replace_all(text, "(\"");
    let text = regex::Regex::new(r#""\s*,\s+&\["#)
        .unwrap()
        .replace_all(&text, "\", &[");
    let name = |s: &str| {
        s.split_once('"')
            .filter(|(n, _)| {
                !n.is_empty()
                    && n.chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-_./".contains(c))
            })
            .map(|(n, after)| (n.to_string(), after.to_string()))
    };
    let starts = |before: &str, after: &str| {
        before.ends_with("Command::new") || before.ends_with("run") || after.starts_with(", &[")
    };
    let mut out = BTreeSet::new();
    let mut before = "";
    for part in text.split("(\"") {
        if let Some((n, _)) = name(part).filter(|(_, after)| starts(before, after)) {
            out.insert(n);
        }
        before = part;
    }
    out
}

#[test]
fn zendo_starts_only_the_known_programs() {
    let (starters, known) = (starters(), known());
    let new: Vec<&String> = starters
        .iter()
        .filter(|f| !known.iter().any(|k| covers(&k.name, f)))
        .collect();
    assert!(
        new.is_empty(),
        "these files start a program, and they are not in [external_programs] of tests/lists-baseline.toml. zendo needs no utility: do the work in the code of zendo. Add a file only when the user approves its program (#229):\n{new:#?}"
    );
    let stale: Vec<&str> = known
        .iter()
        .map(|k| k.name.as_str())
        .filter(|k| !starters.iter().any(|f| covers(k, f)))
        .collect();
    assert!(
        stale.is_empty(),
        "these entries of [external_programs] of tests/lists-baseline.toml start no program any more; remove them:\n{stale:#?}"
    );
}

// A new program in a file that starts programs already: the names in the file and in
// `[external_programs]` are the same.
#[test]
fn a_known_file_names_only_its_known_programs() {
    let differs = |entry: &Exception| {
        let file = &entry.name;
        let found = named(&fs::read_to_string(zendo_checks::at(file)).unwrap());
        let known: BTreeSet<String> = entry.strings("programs").into_iter().collect();
        (found != known)
            .then(|| format!("{file}: the file names {found:?}, [external_programs] has {known:?}"))
    };
    let wrong: Vec<String> = known()
        .iter()
        .filter(|k| !k.name.ends_with('/'))
        .filter_map(differs)
        .collect();
    assert!(
        wrong.is_empty(),
        "the programs of these files and of [external_programs] of tests/lists-baseline.toml differ. zendo needs no utility: add a program only when the user approves it (#229):\n{wrong:#?}"
    );
}

// The check sees a program in each of the three forms, and no other text.
#[test]
fn the_check_finds_the_names_of_programs() {
    let text = r#"Command::new("git").arg("status"); run("npm", &["ping"], env); [("xclip", &["-o"]), ("pw-cat", &[])]; o.ok("node", v); format!("{x}"); Command::new("/bin/sh")"#;
    assert_eq!(
        named(text).into_iter().collect::<Vec<_>>(),
        ["/bin/sh", "git", "npm", "pw-cat", "xclip"]
    );
}

// ADR 0040: rustfmt puts the arguments of a long call and the parts of a long row of a table on
// lines of their own; the check still sees each program.
#[test]
fn the_check_finds_a_program_on_a_line_of_its_own() {
    let text = "Command::new(\n    \"git\",\n)\nrun(\n    \"npm\",\n    &[\"install\"],\n)\n[(\n    \"paplay\",\n    &[\n        \"--raw\",\n    ],\n)]\no.ok(\n    \"node\",\n    v,\n)";
    assert_eq!(
        named(text).into_iter().collect::<Vec<_>>(),
        ["git", "npm", "paplay"]
    );
}

/// The source folders of the crates whose unit tests start no program: each crate of `crates/` but
/// the runtime. A test that starts a program, such as `git` or `sh`, is in the root `tests/`
/// (ADR 0049, Tests). The runtime keeps unit tests that start a program while each needs an item
/// that only the crate reaches (plan R1 part 2): no item is widened for a test.
fn below_the_runtime() -> Vec<PathBuf> {
    zendo_checks::folders("src")
        .into_iter()
        .filter(|src| src.starts_with("crates") && !src.starts_with("crates/zendo-runtime"))
        .map(zendo_checks::at)
        .collect()
}

/// The unit tests (`*_tests.rs`) under the folders `srcs` that call a start of `STARTS`.
fn unit_test_starters(srcs: &[PathBuf]) -> Vec<PathBuf> {
    let mut files = Vec::new();
    srcs.iter().for_each(|src| unit_tests(src, &mut files));
    let starts = |p: &PathBuf| {
        let text = fs::read_to_string(p).unwrap();
        STARTS.iter().any(|s| text.contains(s))
    };
    let mut out: Vec<PathBuf> = files.into_iter().filter(starts).collect();
    out.sort();
    out
}

/// The files `*_tests.rs` under `dir`.
fn unit_tests(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            unit_tests(&p, out);
        } else if p.to_string_lossy().ends_with("_tests.rs") {
            out.push(p);
        }
    }
}

// ADR 0049, Tests: a unit test of a crate below the runtime starts no program; a test that starts
// one, such as `git` or `sh`, is in the root `tests/`.
#[test]
fn no_unit_test_below_the_runtime_starts_a_program() {
    let found = unit_test_starters(&below_the_runtime());
    assert!(
        found.is_empty(),
        "these unit tests start a program: a test that starts one is in the root tests/ (ADR 0049):\n{found:#?}"
    );
}

// The guard sees a start in a unit test of a crate below the runtime, and neither a start in a
// file of the program nor a unit test that starts nothing.
#[test]
fn the_guard_finds_a_start_in_a_unit_test() {
    let dir = test_folder::temp("zendo-checks-unit-starts");
    let _ = fs::remove_dir_all(&dir);
    let src = dir.join("crates/zendo-core/src/core");
    fs::create_dir_all(&src).unwrap();
    for (file, text) in [
        (
            "a_tests.rs",
            "let _ = process::Command::new(\"git\").status();",
        ),
        ("b.rs", "let _ = Command::new(\"git\").status();"),
        ("c_tests.rs", "let _ = Command::output;"),
        ("d_tests.rs", "let b = CommandBuilder::new(\"sh\");"),
    ] {
        fs::write(src.join(file), text).unwrap();
    }
    let found = unit_test_starters(&[dir.join("crates/zendo-core/src")]);
    assert_eq!(found, [src.join("a_tests.rs"), src.join("d_tests.rs")]);
    let _ = fs::remove_dir_all(&dir);
}
