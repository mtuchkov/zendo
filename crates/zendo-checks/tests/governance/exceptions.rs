//! Issue #229: an exception of a check of `crates/zendo-checks/tests/governance/` stays an
//! exception. Each named exception is an item of a table of a baseline file
//! `tests/*-baseline.toml`: an inline table with its `reason` and one end, `issue = <number>`, the
//! issue that removes it, or `by_design = "<date>"`, the date on which the user approved it. Each number of a baseline above
//! 0 is an exception too, with its item in the table `[numbers]` of its file. The checks read their
//! lists from these tables, so `.githooks/baseline-check.sh --base` sees each new exception.
//!
//! This check needs no network: `.githooks/exception-issues.sh` asks GitHub in CI whether the
//! issue of an exception is closed, from the same tables.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};
use zendo_test_support::test_folder;

/// The baseline of the named lists that hold no number.
pub const LISTS: &str = "tests/lists-baseline.toml";

/// The table of each baseline that gives each number above 0 its reason and its end.
const NUMBERS: &str = "numbers";

/// The table of the graph baseline that names the keys of a report with no gate (ADR 0048): its
/// items are no exceptions. Another baseline has no such table (`.githooks/baseline-check.sh`).
const INFORMATION: (&str, &str) = ("tests/graph-baseline.toml", "information");

/// The key of the count of all exceptions, which is no exception itself.
pub const COUNT: &str = "governance_exceptions";

fn script() -> PathBuf {
    zendo_checks::at(".githooks/exception-issues.sh")
}

/// An item of a table of a baseline: its file, its table, its name and its inline table.
pub struct Exception {
    pub file: String,
    pub table: String,
    pub name: String,
    pub value: toml::Value,
}

impl Exception {
    /// The strings of the array `field` of the item.
    pub fn strings(&self, field: &str) -> Vec<String> {
        let items = self.value.get(field).and_then(toml::Value::as_array);
        let strings = items.into_iter().flatten().filter_map(toml::Value::as_str);
        strings.map(str::to_string).collect()
    }

    /// The end of the item as the report shows it: `issue 187`, `by design 2026-11-20`.
    pub fn end(&self) -> String {
        match (
            self.issue(),
            self.value.get("by_design").and_then(toml::Value::as_str),
        ) {
            (Some(n), None) => format!("issue {n}"),
            (None, Some(date)) => format!("by design {date}"),
            _ => String::new(),
        }
    }

    /// The issue that removes the item, if it names one.
    pub fn issue(&self) -> Option<i64> {
        self.value.get("issue").and_then(toml::Value::as_integer)
    }

    /// The problem of the item: no reason, or not one end that is an issue or a date.
    fn problem(&self) -> Option<String> {
        let named = format!("`{}.{}` of {}", self.table, self.name, self.file);
        if !self.value.is_table() {
            return Some(format!(
                "{named} is no inline table: write `{{ reason = \"...\", issue = <number> }}`."
            ));
        }
        let reason = self.value.get("reason").and_then(toml::Value::as_str);
        if reason.is_none_or(|r| r.trim().is_empty()) {
            return Some(format!(
                "{named} needs a `reason`: what the exception lets pass, and why."
            ));
        }
        let issue = self
            .value
            .get("issue")
            .map(|v| v.as_integer().is_some_and(|n| n > 0));
        let date = self
            .value
            .get("by_design")
            .map(|v| v.as_str().is_some_and(is_date));
        match (issue, date) {
            (Some(true), None) | (None, Some(true)) => None,
            _ => Some(format!(
                "{named} needs one end: `issue = <number>`, the issue that removes it, or \
                 `by_design = \"YYYY-MM-DD\"`, the date on which the user approved it (#229)."
            )),
        }
    }
}

/// True for a date `YYYY-MM-DD` with a month and a day that can be.
fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let number = |part: &str, len: usize| {
        (part.len() == len && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse::<u32>().ok())
            .flatten()
    };
    match parts.as_slice() {
        [y, m, d] => {
            number(y, 4).is_some()
                && number(m, 2).is_some_and(|m| (1..=12).contains(&m))
                && number(d, 2).is_some_and(|d| (1..=31).contains(&d))
        }
        _ => false,
    }
}

fn root() -> &'static Path {
    zendo_checks::root()
}

/// The baseline files of `tests/`, from the root of the crate, sorted.
pub fn files() -> Vec<String> {
    let entries = fs::read_dir(zendo_checks::at("tests")).unwrap().flatten();
    let names = entries.filter_map(|e| e.file_name().to_str().map(str::to_string));
    let mut files: Vec<String> = names
        .filter(|n| n.ends_with("-baseline.toml"))
        .map(|n| format!("tests/{n}"))
        .collect();
    files.sort();
    files
}

/// The baseline `text` of the file `file`, as a table.
fn parse(file: &str, text: &str) -> toml::Table {
    text.parse().unwrap_or_else(|e| panic!("{file}: {e}"))
}

/// The items of each table of the baseline `text` of the file `file`, by table and name, but the
/// table `[information]` of the graph baseline, whose items are no exceptions (ADR 0048).
pub fn of_text(file: &str, text: &str) -> Vec<Exception> {
    let tables = parse(file, text)
        .into_iter()
        .filter_map(|(table, value)| match value {
            toml::Value::Table(items) if (file, table.as_str()) != INFORMATION => {
                Some((table, items))
            }
            _ => None,
        });
    let items = tables.flat_map(|(table, items)| {
        items.into_iter().map(move |(name, value)| Exception {
            file: file.to_string(),
            table: table.clone(),
            name,
            value,
        })
    });
    let mut items: Vec<Exception> = items.collect();
    items.sort_by(|a, b| (&a.table, &a.name).cmp(&(&b.table, &b.name)));
    items
}

/// The items of each table of each baseline of `tests/`.
pub fn all() -> Vec<Exception> {
    files()
        .iter()
        .flat_map(|file| of_text(file, &read(file)))
        .collect()
}

/// The text of the file `file` of the crate.
fn read(file: &str) -> String {
    fs::read_to_string(zendo_checks::at(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

/// The items of the table `table` of the baseline `file`, none when it has no such table; the
/// check of a list reads its list so.
pub fn list(file: &str, table: &str) -> Vec<Exception> {
    let items = of_text(file, &read(file)).into_iter();
    items.filter(|e| e.table == table).collect()
}

/// What is wrong with the exceptions of the baseline `text` of the file `file`: an item with no
/// reason, with no end or with two, an end that is no issue and no date, a number above 0 with no
/// item in `[numbers]`, and an item of `[numbers]` with no number above 0.
pub fn problems(file: &str, text: &str) -> Vec<String> {
    let items = of_text(file, text);
    let numbered: Vec<&str> = items
        .iter()
        .filter(|e| e.table == NUMBERS)
        .map(|e| e.name.as_str())
        .collect();
    let table = parse(file, text);
    let above: Vec<&String> = table
        .iter()
        .filter(|(k, v)| *k != COUNT && v.as_integer().is_some_and(|n| n > 0))
        .map(|(k, _)| k)
        .collect();
    let bad = items.iter().filter_map(Exception::problem);
    let bare = above.iter().filter(|k| !numbered.contains(&k.as_str())).map(|k| {
        format!("`{k}` of {file} is {} and has no item in [{NUMBERS}]: give it its reason and its issue, or fix its items", table[k.as_str()])
    });
    let stray = numbered
        .iter()
        .filter(|n| !above.iter().any(|k| k == *n))
        .map(|n| {
            format!("`{NUMBERS}.{n}` of {file} names no number above 0 of the file: delete it")
        });
    bad.chain(bare).chain(stray).collect()
}

/// A run of the script with `args` in `dir`, with `gh` from `path` first.
fn run(dir: &Path, path: &Path, args: &[&str]) -> Output {
    let paths = env::var_os("PATH").unwrap_or_default();
    let mut all = vec![path.to_path_buf()];
    all.extend(env::split_paths(&paths));
    Command::new("sh")
        .arg(script())
        .args(args)
        .current_dir(dir)
        .env("PATH", env::join_paths(all).unwrap())
        .output()
        .unwrap()
}

/// A folder of its own for a test of the script, empty at its start: a repository with one
/// baseline of exceptions, and a `gh` that calls each issue of `closed` closed.
fn scratch(name: &str, baseline: &str, closed: &[i64]) -> PathBuf {
    let dir = test_folder::own(env::temp_dir().join(format!(
        "zendo-exception-issues-{name}-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("repo/tests")).unwrap();
    fs::create_dir_all(dir.join("bin")).unwrap();
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir.join("repo"))
            .args(args)
            .output();
        assert!(out.unwrap().status.success(), "git {args:?}");
    };
    git(&["init", "-q", "-b", "main"]);
    fs::write(dir.join("repo/tests/a-baseline.toml"), baseline).unwrap();
    let cases: String = closed
        .iter()
        .map(|n| format!("  *\" {n} \"*) echo CLOSED ;;\n"))
        .collect();
    let gh = format!(
        "#!/bin/sh\ncase \" $* \" in\n{cases}  *\" 404 \"*) echo 'not found' >&2; exit 1 ;;\n  *) echo OPEN ;;\nesac\n"
    );
    fs::write(dir.join("bin/gh"), gh).unwrap();
    let chmod = Command::new("chmod")
        .arg("+x")
        .arg(dir.join("bin/gh"))
        .status();
    assert!(chmod.unwrap().success());
    dir
}

/// The output of a run, both streams.
fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

/// A baseline with a number, its item, and a table of two items.
const SAMPLE: &str = "# A.\nold = 2\n\n[numbers]\nold = { reason = \"r\", issue = 5 }\n\n\
                      [kept]\n\"a::B\" = { reason = \"input\", issue = 187 }\n\
                      \"src/x.rs\" = { programs = [\"git\"], reason = \"git\", by_design = \"2026-11-20\" }\n";

// Issue #229: each exception of each baseline names its reason and its end, each number above 0
// has its item, and each item of [numbers] its number.
#[test]
fn each_exception_names_its_issue_or_its_approval() {
    let found: Vec<String> = files()
        .iter()
        .flat_map(|file| problems(file, &fs::read_to_string(zendo_checks::at(file)).unwrap()))
        .collect();
    assert!(found.is_empty(), "{}", found.join("\n"));
    assert!(
        files().iter().any(|f| f == LISTS),
        "{LISTS} is a baseline of tests/"
    );
    // The check reads each item of the files, not fewer: the count of the items is the number
    // `governance_exceptions` of the graph baseline.
    let graph = fs::read_to_string(zendo_checks::at("tests/graph-baseline.toml")).unwrap();
    let number = graph
        .lines()
        .find_map(|line| line.strip_prefix(&format!("{COUNT} = ")))
        .and_then(|n| n.trim().parse::<usize>().ok())
        .unwrap_or_else(|| panic!("{COUNT} in tests/graph-baseline.toml"));
    assert_eq!(
        all().len(),
        number,
        "the check reads the items of each baseline"
    );
}

// Issue #229: the check reads the name, the reason, the end and the data of an item.
#[test]
fn the_check_reads_each_item_of_a_table() {
    let items = of_text("tests/a-baseline.toml", SAMPLE);
    let names: Vec<String> = items
        .iter()
        .map(|e| format!("{}.{}", e.table, e.name))
        .collect();
    assert_eq!(names, ["kept.a::B", "kept.src/x.rs", "numbers.old"]);
    let ends: Vec<String> = items.iter().map(Exception::end).collect();
    assert_eq!(ends, ["issue 187", "by design 2026-11-20", "issue 5"]);
    assert_eq!(items[1].strings("programs"), ["git"]);
    assert_eq!(
        items.iter().map(Exception::issue).collect::<Vec<_>>(),
        [Some(187), None, Some(5)]
    );
    assert!(problems("tests/a-baseline.toml", SAMPLE).is_empty());
}

// Issue #229: a list with no items, or with no table, is empty: the check of the list then lets no
// exception pass.
#[test]
fn a_list_without_its_table_is_empty() {
    assert!(list(LISTS, "no_such_table").is_empty());
    assert!(!list(LISTS, "external_programs").is_empty());
}

// Issue #229: an item without a reason, without an end, with two ends, or with an end that is no
// issue and no date fails; "pending" is no date.
#[test]
fn an_exception_without_its_end_fails() {
    let one = |item: &str| {
        let text = format!("[kept]\n\"a::B\" = {item}\n");
        let found = problems("tests/a-baseline.toml", &text);
        assert_eq!(found.len(), 1, "one problem in {item}: {found:#?}");
        found[0].clone()
    };
    let named = "`kept.a::B` of tests/a-baseline.toml";
    assert!(one("{ issue = 187 }").starts_with(&format!("{named} needs a `reason`")));
    assert!(
        one("{ reason = \" \", issue = 187 }").starts_with(&format!("{named} needs a `reason`"))
    );
    for item in [
        "{ reason = \"r\" }",
        "{ reason = \"r\", issue = 1, by_design = \"2026-12-13\" }",
        "{ reason = \"r\", by_design = \"pending\" }",
        "{ reason = \"r\", by_design = \"2026-13-01\" }",
        "{ reason = \"r\", issue = 0 }",
        "{ reason = \"r\", issue = \"187\" }",
    ] {
        assert!(
            one(item).starts_with(&format!("{named} needs one end")),
            "{item}"
        );
    }
    assert!(one("\"r\"").starts_with(&format!("{named} is no inline table")));
}

// Issue #229: a number above 0 is an exception with its item in [numbers]; an item of [numbers]
// names a number above 0 of its file; the count of the exceptions needs no item.
#[test]
fn each_number_above_0_has_its_item() {
    let file = "tests/a-baseline.toml";
    let found = problems(file, "old = 2\nnew = 0\ngovernance_exceptions = 9\n");
    assert_eq!(
        found,
        [
            "`old` of tests/a-baseline.toml is 2 and has no item in [numbers]: give it its reason and its issue, or fix its items"
        ]
    );
    let found = problems(file, "[numbers]\nold = { reason = \"r\", issue = 5 }\n");
    assert_eq!(
        found,
        ["`numbers.old` of tests/a-baseline.toml names no number above 0 of the file: delete it"]
    );
}

// Issue #229: the script of CI lists each issue of an exception, and fails while one is closed;
// the check of `cargo test` stays offline.
#[test]
fn a_closed_issue_of_an_exception_fails_in_ci() {
    let dir = scratch("closed", SAMPLE, &[187]);
    let out = run(&dir.join("repo"), &dir.join("bin"), &["--list"]);
    assert!(out.status.success(), "{}", text(&out));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "5 numbers.old tests/a-baseline.toml\n187 kept.a::B tests/a-baseline.toml\n"
    );
    let out = run(&dir.join("repo"), &dir.join("bin"), &[]);
    assert!(!out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains(
            "✗ issue #187 is closed, and its exceptions stay: kept.a::B of tests/a-baseline.toml"
        ),
        "{}",
        text(&out)
    );
    assert!(!text(&out).contains("#5 is closed"), "{}", text(&out));
    let dir = scratch("open", SAMPLE, &[]);
    let out = run(&dir.join("repo"), &dir.join("bin"), &[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("✓ exception-issues: the 2 issues of the exceptions are open"));
}

// Issue #229: an issue that GitHub does not give fails, so a typo or no token is no pass.
#[test]
fn an_issue_that_github_does_not_give_fails() {
    let baseline = "[kept]\n\"a::B\" = { reason = \"input\", issue = 404 }\n";
    let dir = scratch("missing", baseline, &[]);
    let out = run(&dir.join("repo"), &dir.join("bin"), &[]);
    assert!(!out.status.success(), "{}", text(&out));
    assert!(
        text(&out).contains("✗ issue #404 of kept.a::B"),
        "{}",
        text(&out)
    );
}

// Issue #229: the issues that the script reads are the issues that this check reads.
#[test]
fn the_script_reads_the_issues_of_the_check() {
    let out = Command::new("sh")
        .arg(script())
        .arg("--list")
        .current_dir(root())
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let mut listed: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect();
    let mut found: Vec<String> = all()
        .iter()
        .filter_map(|e| {
            e.issue()
                .map(|n| format!("{n} {}.{} {}", e.table, e.name, e.file))
        })
        .collect();
    listed.sort();
    found.sort();
    assert_eq!(listed, found);
    assert!(!listed.is_empty());
}

// Issue #229: the script reads the issue of an item, not a text in its reason.
#[test]
fn the_script_reads_no_issue_in_a_reason() {
    let baseline =
        "[kept]\n\"a::B\" = { reason = \"see \\\"x\\\", issue = 5, here\", issue = 187 }\n";
    let dir = scratch("decoy", baseline, &[]);
    let out = run(&dir.join("repo"), &dir.join("bin"), &["--list"]);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "187 kept.a::B tests/a-baseline.toml\n"
    );
}

// Issue #229: a reason in single quotes, a literal string of TOML, names no issue for the script.
#[test]
fn the_script_reads_no_issue_in_a_literal_string() {
    let baseline =
        "[kept]\n\"a::B\" = { reason = 'see, issue = 5, here', by_design = \"2026-12-13\" }\n";
    let dir = scratch("literal", baseline, &[]);
    let out = run(&dir.join("repo"), &dir.join("bin"), &["--list"]);
    assert_eq!(String::from_utf8_lossy(&out.stdout), "");
}
