//! `.githooks/baseline-check.sh --base <rev>` (issue #223): a number of `tests/graph-baseline.toml`
//! or `tests/core-baseline.toml` shall not go above its value at the base, and the baseline shall
//! not get a named exception that the base does not have. CI runs it against the merge base of a
//! pull request, or against the commit before a push. A key that the tests of the base do not
//! name is new: its number and its names are the start. A key that the tests of the base name and
//! the baseline of the base does not hold was strict at 0.
//!
//! Issue #227: the check reads every baseline of `tests/`, each file `tests/*-baseline.toml`, by
//! the same rules. A key of a file that the base does not have is compared with its value in any
//! baseline of the base, so only a new check starts with its numbers. A key of the base above 0
//! that no baseline of the checkout holds fails: a key leaves at 0, also with its file. A name
//! that the base held in its table, or in a table that a new table takes the place of, is no new
//! exception; a table that holds such a name goes on from the base, and a table of the base with
//! names leaves only empty.
//!
//! Issues #229 and #293: a new exception, or another end of an exception of the base, passes only
//! with the line `Exception approved:` of the user in the body of the pull request and a new end:
//! an issue that the base does not name, or a date of approval between the day before the first
//! commit of the repository and the day after the head, in UTC, not before the date that it
//! replaces.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};
use zendo::runtime::test_folder;

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/baseline-check.sh");

/// The graph baseline of the base: two keys and a table of named exceptions.
const GRAPH: &str = "# The graph.\ngraph_a = 5\ntea_b = 2\n\n[tea_b_kept]\n\"x::Msg::Key\" = { reason = \"input\", issue = 187 }\n";

/// The core baseline of the base.
const CORE: &str = "# The core.\nold_pattern = 3\n";

/// A baseline of the base that is neither the graph nor the core one (issue #227).
const DOCS: &str = "# The docs.\nlong_docs = 16\nwrong_rows = 2\n";

/// The tests of the base: they name each key, `gone` and `short_docs` too, which the baselines of
/// the base do not hold: they are strict at 0.
const TESTS: &str = "fn t() { check(\"graph_a\"); check(\"tea_b\"); check(\"tea_b_kept\"); check(\"old_pattern\"); check(\"gone\"); check(\"long_docs\"); check(\"wrong_rows\"); check(\"short_docs\"); }\n";

fn git(dir: &Path, args: &[&str]) -> String {
    git_on(dir, None, args)
}

/// As `git`, with the date `date` of the author and of the committer of a commit when it is given.
fn git_on(dir: &Path, date: Option<&str>, args: &[&str]) -> String {
    let mut command = Command::new("git");
    if let Some(date) = date {
        command
            .env("GIT_AUTHOR_DATE", date)
            .env("GIT_COMMITTER_DATE", date);
    }
    let out = command
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A repository of its own whose first commit, the base, has three baselines and the tests that
/// name their keys; it starts empty, without what an earlier run left.
fn repo(name: &str) -> PathBuf {
    repo_with(name, &[])
}

/// A repository as `repo` makes it, whose base also has the files `extra`.
fn repo_with(name: &str, extra: &[(&str, &str)]) -> PathBuf {
    repo_on(name, extra, None)
}

/// A repository as `repo_with` makes it, whose first commit has the date `date` when it is given.
fn repo_on(name: &str, extra: &[(&str, &str)], date: Option<&str>) -> PathBuf {
    let dir = test_folder::own(env::temp_dir().join(format!(
        "zendo-baseline-check-{name}-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    write(&dir, "tests/graph-baseline.toml", GRAPH);
    write(&dir, "tests/core-baseline.toml", CORE);
    write(&dir, "tests/docs-baseline.toml", DOCS);
    write(&dir, "tests/governance/check.rs", TESTS);
    for (rel, text) in extra {
        write(&dir, rel, text);
    }
    git(&dir, &["add", "-A"]);
    git_on(&dir, date, &["commit", "-q", "--no-verify", "-m", "base"]);
    dir
}

/// The check of the checkout of `dir` against its first commit.
fn check(dir: &Path) -> Output {
    let base = git(dir, &["rev-list", "--max-parents=0", "HEAD"]);
    check_against(dir, &base)
}

/// The check of the checkout of `dir` against `base`.
fn check_against(dir: &Path, base: &str) -> Output {
    Command::new("sh")
        .arg(SCRIPT)
        .args(["--base", base])
        .current_dir(dir)
        .output()
        .unwrap()
}

/// Commits each change of `dir`: the next base.
fn commit(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--no-verify", "-m", message]);
}

/// Commits each change of `dir` with the date `date`, and gives its hash.
fn commit_on(dir: &Path, message: &str, date: &str) -> String {
    git(dir, &["add", "-A"]);
    git_on(
        dir,
        Some(date),
        &["commit", "-q", "--no-verify", "-m", message],
    );
    git(dir, &["rev-parse", "HEAD"])
}

fn passes(out: &Output) {
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "the check should pass: {text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

fn fails_with(out: &Output, text: &str) {
    let all = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !out.status.success() && all.contains(text),
        "the check should fail with {text:?}: {all}"
    );
}

#[test]
fn the_baselines_of_the_base_pass() {
    passes(&check(&repo("same")));
}

#[test]
fn a_number_above_the_base_fails() {
    let dir = repo("above");
    write(
        &dir,
        "tests/graph-baseline.toml",
        &GRAPH.replace("graph_a = 5", "graph_a = 6"),
    );
    fails_with(
        &check(&dir),
        "`graph_a` of tests/graph-baseline.toml is 6, above 5 at the base",
    );
    let dir = repo("above-core");
    write(
        &dir,
        "tests/core-baseline.toml",
        "# The core.\nold_pattern = 4\n",
    );
    fails_with(
        &check(&dir),
        "`old_pattern` of tests/core-baseline.toml is 4, above 3 at the base",
    );
}

#[test]
fn a_number_below_the_base_and_a_key_at_0_that_leaves_pass() {
    let dir = repo("below");
    write(
        &dir,
        "tests/graph-baseline.toml",
        &GRAPH
            .replace("graph_a = 5", "graph_a = 0")
            .replace("tea_b = 2", "tea_b = 1"),
    );
    passes(&check(&dir));
    commit(&dir, "graph_a at 0");
    write(
        &dir,
        "tests/graph-baseline.toml",
        &GRAPH
            .replace("graph_a = 5\n", "")
            .replace("tea_b = 2", "tea_b = 1"),
    );
    passes(&check_against(&dir, "HEAD"));
}

#[test]
fn a_key_that_was_strict_at_the_base_fails() {
    let dir = repo("strict");
    write(
        &dir,
        "tests/core-baseline.toml",
        "# The core.\nold_pattern = 3\ngone = 1\n",
    );
    fails_with(
        &check(&dir),
        "`gone` of tests/core-baseline.toml is 1, and the base had no line: it was strict at 0",
    );
}

#[test]
fn a_new_key_and_its_names_pass() {
    let dir = repo("new");
    let text = GRAPH.replace("tea_b = 2\n", "tea_b = 2\ntea_c = 9\n")
        + "\n[tea_c_kept]\n\"y::Cmd::Log\" = { reason = \"a log\", issue = 187 }\n";
    write(&dir, "tests/graph-baseline.toml", &text);
    passes(&check(&dir));
}

#[test]
fn a_new_named_exception_fails() {
    let dir = repo("named");
    let text = format!("{GRAPH}\"x::Msg::Paste\" = {{ reason = \"input\", issue = 187 }}\n");
    write(&dir, "tests/graph-baseline.toml", &text);
    fails_with(
        &check(&dir),
        "tea_b_kept.x::Msg::Paste of tests/graph-baseline.toml is a named exception that the base does not have",
    );
    let dir = repo("removed");
    write(
        &dir,
        "tests/graph-baseline.toml",
        "# The graph.\ngraph_a = 5\ntea_b = 2\n\n[tea_b_kept]\n",
    );
    passes(&check(&dir));
}

#[test]
fn a_base_without_the_baselines_passes_and_a_wrong_base_fails() {
    // The base has neither the two baselines nor the tests that check them: their checks are new.
    let dir = repo("no-base");
    write(&dir, "README", "a\n");
    git(&dir, &["add", "-A"]);
    git(
        &dir,
        &[
            "rm",
            "-q",
            "--cached",
            "tests/graph-baseline.toml",
            "tests/core-baseline.toml",
            "tests/governance/check.rs",
        ],
    );
    git(&dir, &["commit", "-q", "--no-verify", "-m", "second"]);
    let out = Command::new("sh")
        .arg(SCRIPT)
        .args(["--base", "HEAD"])
        .current_dir(&dir)
        .output()
        .unwrap();
    passes(&out);
    let out = Command::new("sh")
        .arg(SCRIPT)
        .args(["--base", "no-such-rev"])
        .current_dir(&dir)
        .output()
        .unwrap();
    fails_with(&out, "no-such-rev is no commit");
    let out = Command::new("sh")
        .arg(SCRIPT)
        .current_dir(&dir)
        .output()
        .unwrap();
    fails_with(&out, "usage: .githooks/baseline-check.sh --base <rev>");
}

#[test]
fn a_line_that_the_check_cannot_read_fails() {
    let cases = [
        (
            "quoted-key",
            GRAPH.replace("graph_a = 5", "\"graph_a\" = 50"),
            2,
        ),
        (
            "underscore",
            GRAPH.replace("graph_a = 5", "graph_a = 5_0"),
            2,
        ),
        (
            "single-quotes",
            format!("{GRAPH}'x::Two' = {{ reason = \"r\", issue = 187 }}\n"),
            7,
        ),
        (
            "table-comment",
            GRAPH.replace("[tea_b_kept]", "[tea_b_kept] # c"),
            5,
        ),
    ];
    for (name, text, line) in cases {
        let dir = repo(name);
        write(&dir, "tests/graph-baseline.toml", &text);
        fails_with(
            &check(&dir),
            &format!("line {line} of tests/graph-baseline.toml: the check cannot read it"),
        );
    }
}

#[test]
fn a_number_of_another_baseline_above_the_base_fails() {
    // Issue #227: each file tests/*-baseline.toml, not only the graph and the core one.
    let dir = repo("above-docs");
    write(
        &dir,
        "tests/docs-baseline.toml",
        &DOCS.replace("long_docs = 16", "long_docs = 17"),
    );
    fails_with(
        &check(&dir),
        "`long_docs` of tests/docs-baseline.toml is 17, above 16 at the base",
    );
}

#[test]
fn a_number_of_another_baseline_below_the_base_passes() {
    // Issue #227.
    let dir = repo("below-docs");
    write(
        &dir,
        "tests/docs-baseline.toml",
        &DOCS
            .replace("long_docs = 16", "long_docs = 15")
            .replace("wrong_rows = 2", "wrong_rows = 0"),
    );
    let out = check(&dir);
    passes(&out);
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("no number of tests/docs-baseline.toml"),
        "the check should read tests/docs-baseline.toml: {}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn a_new_key_of_another_baseline_fails_when_the_base_checks_it() {
    // Issue #227: the tests of the base name `short_docs`, so the base had it at 0.
    let dir = repo("new-docs");
    write(
        &dir,
        "tests/docs-baseline.toml",
        &format!("{DOCS}short_docs = 1\n"),
    );
    fails_with(
        &check(&dir),
        "`short_docs` of tests/docs-baseline.toml is 1, and the base had no line: it was strict at 0",
    );
    let dir = repo("new-docs-zero");
    write(
        &dir,
        "tests/docs-baseline.toml",
        &format!("{DOCS}short_docs = 0\n"),
    );
    passes(&check(&dir));
}

#[test]
fn a_new_baseline_file_is_taken_once_and_then_checked() {
    // Issue #227: the pull request that adds the check of a new baseline takes its numbers as
    // they are; the next change cannot raise them.
    let dir = repo("new-file");
    write(
        &dir,
        "tests/style-baseline.toml",
        "# Style.\nlong_lines = 7\n",
    );
    let out = check(&dir);
    passes(&out);
    assert!(
        String::from_utf8_lossy(&out.stdout).contains("the base has no tests/style-baseline.toml"),
        "the check should read tests/style-baseline.toml: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "--no-verify", "-m", "style"]);
    write(
        &dir,
        "tests/style-baseline.toml",
        "# Style.\nlong_lines = 8\n",
    );
    let out = Command::new("sh")
        .arg(SCRIPT)
        .args(["--base", "HEAD"])
        .current_dir(&dir)
        .output()
        .unwrap();
    fails_with(
        &out,
        "`long_lines` of tests/style-baseline.toml is 8, above 7 at the base",
    );
}

#[test]
fn a_line_of_another_baseline_that_the_check_cannot_read_fails() {
    // Issue #227: a list or a nested table is no form that the check reads, also in a baseline
    // file that the base does not have: the next change could not read it.
    for (name, file, text, line) in [
        ("list", "docs", format!("{DOCS}rows = [1, 2]\n"), 4),
        ("nested", "docs", format!("{DOCS}[a.b]\n"), 4),
        ("new-list", "style", "a = 1\nrows = [1, 2]\n".to_string(), 2),
    ] {
        let dir = repo(name);
        write(&dir, &format!("tests/{file}-baseline.toml"), &text);
        fails_with(
            &check(&dir),
            &format!("line {line} of tests/{file}-baseline.toml: the check cannot read it"),
        );
    }
}

/// The files of `tests/` that hold `baseline` in their name, without the code of the tests.
fn baseline_files(dir: &Path, root: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            // The screen snapshots are no baselines, and they are many.
            if name != "snapshots" {
                baseline_files(&path, root, found);
            }
        } else if name.contains("baseline") && !name.ends_with(".rs") {
            let rel = path.strip_prefix(root).unwrap();
            found.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

#[test]
fn the_check_reads_each_baseline_file_of_tests() {
    // Issue #227: a baseline of tests/ that the check does not read could rise without a failed
    // check of CI.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    baseline_files(&root.join("tests"), root, &mut found);
    found.sort();
    let out = Command::new("sh")
        .arg(SCRIPT)
        .arg("--list")
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "baseline-check.sh --list: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut listed: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect();
    listed.sort();
    assert!(
        found.len() >= 4,
        "the baselines of tests/ should be found: {found:?}"
    );
    assert_eq!(
        listed, found,
        "each baseline of tests/ shall be a file tests/<name>-baseline.toml that \
         .githooks/baseline-check.sh reads (issue #227)"
    );
}

#[test]
fn a_renamed_baseline_file_keeps_the_numbers_of_the_base() {
    // Issue #227: a file that the base does not have compares each key with its value in any
    // baseline file of the base.
    let dir = repo("renamed-file");
    git(
        &dir,
        &[
            "mv",
            "tests/core-baseline.toml",
            "tests/core2-baseline.toml",
        ],
    );
    passes(&check(&dir));
    write(
        &dir,
        "tests/core2-baseline.toml",
        "# The core.\nold_pattern = 4\n",
    );
    fails_with(
        &check(&dir),
        "`old_pattern` of tests/core2-baseline.toml is 4, above 3 at the base",
    );
}

#[test]
fn a_new_baseline_file_with_a_key_that_the_base_checks_fails() {
    // Issue #227: the tests of the base name `short_docs`, so the base had it at 0, also when it
    // comes in a new file.
    let dir = repo("new-file-strict");
    write(
        &dir,
        "tests/style-baseline.toml",
        "# Style.\nshort_docs = 1\n",
    );
    fails_with(
        &check(&dir),
        "`short_docs` of tests/style-baseline.toml is 1, and the base had no line: it was strict at 0",
    );
}

#[test]
fn a_deleted_baseline_file_fails_while_a_number_is_above_0() {
    // Issue #227: a key leaves only at 0, also with its file.
    let dir = repo("deleted-file");
    git(&dir, &["rm", "-q", "tests/docs-baseline.toml"]);
    fails_with(
        &check(&dir),
        "`long_docs` of tests/docs-baseline.toml was 16 at the base, and no baseline of the checkout holds it",
    );
    write(
        &dir,
        "tests/docs-baseline.toml",
        "# The docs.\nlong_docs = 0\nwrong_rows = 0\n",
    );
    commit(&dir, "docs at 0");
    git(&dir, &["rm", "-q", "tests/docs-baseline.toml"]);
    passes(&check_against(&dir, "HEAD"));
}

#[test]
fn a_key_above_0_that_vanishes_or_gets_a_new_name_fails() {
    // Issue #227: a key leaves only at 0; a new name is no way around its number.
    let dir = repo("vanished-key");
    write(
        &dir,
        "tests/graph-baseline.toml",
        &GRAPH.replace("graph_a = 5\n", ""),
    );
    fails_with(
        &check(&dir),
        "`graph_a` of tests/graph-baseline.toml was 5 at the base, and no baseline of the checkout holds it",
    );
    let dir = repo("renamed-key");
    write(
        &dir,
        "tests/docs-baseline.toml",
        &DOCS.replace("long_docs = 16", "long_docs2 = 50"),
    );
    fails_with(
        &check(&dir),
        "`long_docs` of tests/docs-baseline.toml was 16 at the base, and no baseline of the checkout holds it",
    );
}

#[test]
fn a_renamed_table_of_named_exceptions_keeps_the_names_of_the_base() {
    // Issue #227: a name that the base held under any table is no new exception; a table that
    // holds such a name goes on from the base, so a new name in it fails.
    let renamed = GRAPH.replace("[tea_b_kept]", "[tea_b_kept2]");
    let dir = repo("renamed-table");
    write(&dir, "tests/graph-baseline.toml", &renamed);
    passes(&check(&dir));
    let text = format!("{renamed}\"new::N\" = {{ reason = \"r\", issue = 187 }}\n");
    write(&dir, "tests/graph-baseline.toml", &text);
    fails_with(
        &check(&dir),
        "tea_b_kept2.new::N of tests/graph-baseline.toml is a named exception that the base does not have",
    );
}

#[test]
fn a_table_of_named_exceptions_leaves_only_empty() {
    // Issue #227: a table of the base with names keeps its header, or one of its names, until
    // the base holds it empty; a new table of new names is then no way around it.
    let dir = repo("table-gone");
    let text = GRAPH.replace(
        "[tea_b_kept]\n\"x::Msg::Key\" = { reason = \"input\", issue = 187 }\n",
        "[tea_c_kept]\n\"y::Other\" = { reason = \"r\", issue = 187 }\n",
    );
    write(&dir, "tests/graph-baseline.toml", &text);
    fails_with(
        &check(&dir),
        "table [tea_b_kept] of tests/graph-baseline.toml held named exceptions at the base",
    );
    write(
        &dir,
        "tests/graph-baseline.toml",
        "# The graph.\ngraph_a = 5\ntea_b = 2\n\n[tea_b_kept]\n",
    );
    commit(&dir, "empty table");
    write(
        &dir,
        "tests/graph-baseline.toml",
        "# The graph.\ngraph_a = 5\ntea_b = 2\n",
    );
    passes(&check_against(&dir, "HEAD"));
}

#[test]
fn a_baseline_file_with_a_space_or_a_non_ascii_name_is_checked() {
    // Issue #227: the list of the base reads each name as it is.
    for (tag, file) in [
        ("space", "tests/my docs-baseline.toml"),
        ("utf8", "tests/döcs-baseline.toml"),
    ] {
        let dir = repo(tag);
        write(&dir, file, "# Odd.\nodd_rows = 1\n");
        commit(&dir, "odd");
        passes(&check_against(&dir, "HEAD"));
        write(&dir, file, "# Odd.\nodd_rows = 2\n");
        fails_with(
            &check_against(&dir, "HEAD"),
            &format!("`odd_rows` of {file} is 2, above 1 at the base"),
        );
        git(&dir, &["rm", "-q", "-f", file]);
        fails_with(
            &check_against(&dir, "HEAD"),
            &format!(
                "`odd_rows` of {file} was 1 at the base, and no baseline of the checkout holds it"
            ),
        );
    }
}

#[test]
fn a_name_of_one_table_of_the_base_copied_into_another_fails() {
    // Issue #227: a name that the base held goes on only in its table, or in the table that
    // takes the place of its table.
    let two = format!("{GRAPH}\n[tea_c_kept]\n\"y::Z\" = {{ reason = \"r\", issue = 187 }}\n");
    let dir = repo("copied-name");
    write(&dir, "tests/graph-baseline.toml", &two);
    commit(&dir, "two tables");
    let text = format!("{two}\"x::Msg::Key\" = {{ reason = \"input\", issue = 187 }}\n");
    write(&dir, "tests/graph-baseline.toml", &text);
    fails_with(
        &check_against(&dir, "HEAD"),
        "tea_c_kept.x::Msg::Key of tests/graph-baseline.toml is a named exception that the base does not have",
    );
}

/// The check of the checkout of `dir` against its first commit, with the body of the pull request
/// `body` in the variable `PR_BODY`, as CI gives it.
fn check_with_body(dir: &Path, body: &str) -> Output {
    let base = git(dir, &["rev-list", "--max-parents=0", "HEAD"]);
    check_body_against(dir, &base, body)
}

/// The check of the checkout of `dir` against `base`, with the body `body` of the pull request.
fn check_body_against(dir: &Path, base: &str, body: &str) -> Output {
    Command::new("sh")
        .arg(SCRIPT)
        .args(["--base", base])
        .current_dir(dir)
        .env("PR_BODY", body)
        .output()
        .unwrap()
}

/// The date of the commit `rev` of `dir`, `YYYY-MM-DD`.
fn date_of(dir: &Path, rev: &str) -> String {
    git(dir, &["show", "-s", "--format=%cs", rev])
}

#[test]
fn a_new_exception_with_a_new_issue_and_its_approval_passes() {
    // Issue #229: a new exception comes in only with a new end and the line of the user in the
    // body of the pull request.
    let dir = repo("approved");
    let text = format!("{GRAPH}\"x::Msg::Paste\" = {{ reason = \"input\", issue = 240 }}\n");
    write(&dir, "tests/graph-baseline.toml", &text);
    let named = "tea_b_kept.x::Msg::Paste of tests/graph-baseline.toml is a named exception that the base does not have";
    fails_with(&check_with_body(&dir, "No line."), named);
    fails_with(
        &check_with_body(&dir, "No line."),
        "add the line `Exception approved: tea_b_kept.x::Msg::Paste`",
    );
    passes(&check_with_body(
        &dir,
        "Text.\r\nException approved: tea_b_kept.x::Msg::Paste\r\nMore.",
    ));
    fails_with(
        &check_with_body(&dir, "Exception approved: tea_b_kept.x::Msg::Other"),
        named,
    );
}

#[test]
fn a_new_exception_with_an_issue_of_the_base_or_a_date_before_the_repository_fails() {
    // Issue #229: an approval names a new end: an issue that no exception of the base names, or a
    // date of approval. Issue #293: a date before the first commit of the repository is no date
    // of approval.
    let dir = repo("old-end");
    let body = "Exception approved: tea_b_kept.x::Msg::Paste";
    let with = |end: &str| format!("{GRAPH}\"x::Msg::Paste\" = {{ reason = \"input\", {end} }}\n");
    write(&dir, "tests/graph-baseline.toml", &with("issue = 187"));
    fails_with(
        &check_with_body(&dir, body),
        "its end, issue 187, is not new: an approved exception names a new issue or the date of its approval",
    );
    write(
        &dir,
        "tests/graph-baseline.toml",
        &with("by_design = \"2000-01-01\""),
    );
    fails_with(
        &check_with_body(&dir, body),
        "its end, by_design 2000-01-01, is before the first commit of the repository",
    );
    let today = date_of(&dir, "HEAD");
    write(
        &dir,
        "tests/graph-baseline.toml",
        &with(&format!("by_design = \"{today}\"")),
    );
    passes(&check_with_body(&dir, body));
}

/// The graph baseline of the base with the item `x::Msg::Paste` and its end `end`.
fn graph_with_paste(end: &str) -> String {
    format!("{GRAPH}\"x::Msg::Paste\" = {{ reason = \"input\", {end} }}\n")
}

#[test]
fn a_true_date_of_approval_before_the_base_passes() {
    // Issue #293: in a stack of pull requests the base is the head of the pull request below,
    // which can be newer than the approval of the user. A true date of approval passes: the
    // window starts at the first commit of the repository, not at the base.
    let dir = repo_on("before-base", &[], Some("2026-01-01T12:00:00Z"));
    write(&dir, "tests/below.txt", "the pull request below\n");
    let base = commit_on(&dir, "below", "2026-01-10T12:00:00Z");
    write(
        &dir,
        "tests/graph-baseline.toml",
        &graph_with_paste("by_design = \"2026-01-05\""),
    );
    commit_on(&dir, "head", "2026-01-10T13:00:00Z");
    let body = "Exception approved: tea_b_kept.x::Msg::Paste";
    passes(&check_body_against(&dir, &base, body));
    // The line of the user is the gate: the same old date fails without it.
    fails_with(
        &check_body_against(&dir, &base, ""),
        "tea_b_kept.x::Msg::Paste of tests/graph-baseline.toml is a named exception that the base does not have",
    );
}

#[test]
fn the_window_of_a_date_of_approval_is_one_day_wider_than_the_commits_in_utc() {
    // Issue #293: the user dates an approval in the zone of the user, the check reads the commits
    // in UTC. A date one day before the first commit or after the head passes, two days fail.
    let dir = repo_on("zones", &[], Some("2026-01-01T02:00:00+09:00"));
    let base = git(&dir, &["rev-parse", "HEAD"]);
    let body = "Exception approved: tea_b_kept.x::Msg::Paste";
    let check_end = |date: &str| {
        let end = format!("by_design = \"{date}\"");
        write(&dir, "tests/graph-baseline.toml", &graph_with_paste(&end));
        commit_on(&dir, date, "2026-01-10T23:30:00-08:00");
        check_body_against(&dir, &base, body)
    };
    passes(&check_end("2025-12-30"));
    fails_with(&check_end("2025-12-29"), "is before the first commit");
    passes(&check_end("2026-01-12"));
    fails_with(&check_end("2026-01-13"), "is after the day of the head");
}

#[test]
fn the_window_starts_at_the_earliest_of_several_first_commits() {
    // Issue #293: a repository that merged an unrelated history has two first commits; the window
    // of a date of approval starts at the earlier one, also when git lists the later one first.
    let dir = repo_on("two-roots", &[], Some("2026-01-08T12:00:00Z"));
    git(&dir, &["checkout", "-q", "--orphan", "other"]);
    git(&dir, &["rm", "-q", "-r", "--cached", "."]);
    write(&dir, "other.txt", "an unrelated history\n");
    git(&dir, &["add", "other.txt"]);
    git_on(
        &dir,
        Some("2026-01-01T12:00:00Z"),
        &["commit", "-q", "--no-verify", "-m", "other root"],
    );
    git(&dir, &["checkout", "-q", "-f", "main"]);
    let base = git(&dir, &["rev-parse", "HEAD"]);
    git_on(
        &dir,
        Some("2026-01-09T12:00:00Z"),
        &[
            "merge",
            "-q",
            "--no-verify",
            "--allow-unrelated-histories",
            "-m",
            "merge",
            "other",
        ],
    );
    write(
        &dir,
        "tests/graph-baseline.toml",
        &graph_with_paste("by_design = \"2026-01-03\""),
    );
    commit_on(&dir, "head", "2026-01-10T12:00:00Z");
    let body = "Exception approved: tea_b_kept.x::Msg::Paste";
    passes(&check_body_against(&dir, &base, body));
}

#[test]
fn a_shallow_clone_fails_with_a_message_that_it_needs_the_whole_history() {
    // Issue #293: a shallow clone takes its oldest commit for the first commit of the repository,
    // so the check stops with code 2 and asks for the whole history.
    let dir = repo_on("shallow-source", &[], Some("2026-01-01T12:00:00Z"));
    write(&dir, "tests/below.txt", "below\n");
    commit_on(&dir, "below", "2026-01-05T12:00:00Z");
    write(&dir, "tests/head.txt", "head\n");
    commit_on(&dir, "head", "2026-01-10T12:00:00Z");
    let clone = test_folder::own(env::temp_dir().join(format!(
        "zendo-baseline-check-shallow-clone-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&clone);
    let url = format!("file://{}", dir.display());
    let target = clone.to_string_lossy().into_owned();
    git(&dir, &["clone", "-q", "--depth", "1", &url, &target]);
    let out = check_against(&clone, "HEAD");
    assert_eq!(
        out.status.code(),
        Some(2),
        "the exit code of a shallow clone"
    );
    fails_with(
        &out,
        "baseline-check needs the whole history of the repository (git fetch --unshallow)",
    );
}

#[test]
fn a_changed_date_before_the_date_that_it_replaces_fails() {
    // Issue #293: a new approval of an exception comes after the approval that it replaces.
    let old = graph_with_paste("by_design = \"2026-01-08\"");
    let extra = [("tests/graph-baseline.toml", old.as_str())];
    let dir = repo_on("older", &extra, Some("2026-01-01T12:00:00Z"));
    let base = git(&dir, &["rev-parse", "HEAD"]);
    let body = "Exception approved: tea_b_kept.x::Msg::Paste";
    let check_end = |date: &str| {
        let end = format!("by_design = \"{date}\"");
        write(&dir, "tests/graph-baseline.toml", &graph_with_paste(&end));
        commit_on(&dir, date, "2026-01-10T12:00:00Z");
        check_body_against(&dir, &base, body)
    };
    fails_with(
        &check_end("2026-01-05"),
        "its end, by_design 2026-01-05, is before by_design 2026-01-08, the approval that it replaces",
    );
    passes(&check_end("2026-01-09"));
}

#[test]
fn a_new_exception_with_the_name_of_another_table_replaces_no_date() {
    // Issue #293: a new exception replaces no approval, also when another table of the base holds
    // the same name with a later date.
    let base = format!(
        "{}\n[tea_c_kept]\n\"y::Z\" = {{ reason = \"r\", issue = 187 }}\n",
        graph_with_paste("by_design = \"2026-01-10\"")
    );
    let extra = [("tests/graph-baseline.toml", base.as_str())];
    let dir = repo_on("other-table", &extra, Some("2026-01-01T12:00:00Z"));
    let first = git(&dir, &["rev-parse", "HEAD"]);
    let new = "\"x::Msg::Paste\" = { reason = \"input\", by_design = \"2026-01-05\" }\n";
    write(&dir, "tests/graph-baseline.toml", &format!("{base}{new}"));
    commit_on(&dir, "head", "2026-01-10T13:00:00Z");
    let body = "Exception approved: tea_c_kept.x::Msg::Paste";
    passes(&check_body_against(&dir, &first, body));
}

#[test]
fn a_renamed_table_keeps_the_end_of_its_own_name_only() {
    // Issues #227 and #293: the end that a renamed table replaces is the end of the name in the
    // table that it takes the place of, not in another table of the base that the head still has.
    let base = format!(
        "{}\n[old_t]\n\"x::Msg::Paste\" = {{ reason = \"r\", issue = 187 }}\n",
        graph_with_paste("by_design = \"2026-01-10\"")
    );
    let extra = [("tests/graph-baseline.toml", base.as_str())];
    let dir = repo_on("renamed-own-end", &extra, Some("2026-01-01T12:00:00Z"));
    let first = git(&dir, &["rev-parse", "HEAD"]);
    write(
        &dir,
        "tests/graph-baseline.toml",
        &base.replace("[old_t]", "[new_t]"),
    );
    commit_on(&dir, "renamed", "2026-01-10T13:00:00Z");
    passes(&check_body_against(&dir, &first, ""));
    let dated = base.replace("[old_t]", "[new_t]").replace(
        "reason = \"r\", issue = 187",
        "reason = \"r\", by_design = \"2026-01-05\"",
    );
    write(&dir, "tests/graph-baseline.toml", &dated);
    commit_on(&dir, "dated", "2026-01-10T14:00:00Z");
    let body = "Exception approved: new_t.x::Msg::Paste";
    passes(&check_body_against(&dir, &first, body));
}

#[test]
fn two_merged_tables_keep_the_ends_of_both() {
    // Issues #227 and #293: a table that takes the place of several tables of the base keeps the
    // end of any of them, and a new date comes after the latest of their dates, also when that
    // date is not in the first of them.
    let table =
        |name: &str, end: &str| format!("\n[{name}]\n\"y::P\" = {{ reason = \"r\", {end} }}\n");
    let base = format!(
        "{GRAPH}{}{}{}",
        table("o1", "by_design = \"2026-01-03\""),
        table("o2", "by_design = \"2026-01-08\""),
        table("o3", "issue = 2")
    );
    let extra = [("tests/graph-baseline.toml", base.as_str())];
    let dir = repo_on("merged-tables", &extra, Some("2026-01-01T12:00:00Z"));
    let first = git(&dir, &["rev-parse", "HEAD"]);
    let merged = |end: &str| format!("{GRAPH}\n[n]\n\"y::P\" = {{ reason = \"r\", {end} }}\n");
    write(&dir, "tests/graph-baseline.toml", &merged("issue = 2"));
    commit_on(&dir, "merged", "2026-01-10T12:00:00Z");
    passes(&check_body_against(&dir, &first, ""));
    write(
        &dir,
        "tests/graph-baseline.toml",
        &merged("by_design = \"2026-01-05\""),
    );
    commit_on(&dir, "older", "2026-01-10T13:00:00Z");
    let body = "Exception approved: n.y::P";
    fails_with(
        &check_body_against(&dir, &first, body),
        "is before by_design 2026-01-08, the approval that it replaces",
    );
    write(
        &dir,
        "tests/graph-baseline.toml",
        &merged("by_design = \"2026-01-09\""),
    );
    commit_on(&dir, "newer", "2026-01-10T14:00:00Z");
    passes(&check_body_against(&dir, &first, body));
    // The line of the user is the gate: the same date fails without it.
    fails_with(
        &check_body_against(&dir, &first, ""),
        "n.y::P of tests/graph-baseline.toml has the end by_design 2026-01-09",
    );
}

#[test]
fn a_date_that_is_no_day_of_the_calendar_fails() {
    // Issue #293: a date of approval is a day of the calendar.
    let dir = repo_on("calendar", &[], Some("2026-01-01T12:00:00Z"));
    let base = git(&dir, &["rev-parse", "HEAD"]);
    write(
        &dir,
        "tests/graph-baseline.toml",
        &graph_with_paste("by_design = \"2026-02-30\""),
    );
    commit_on(&dir, "head", "2026-03-10T12:00:00Z");
    let body = "Exception approved: tea_b_kept.x::Msg::Paste";
    fails_with(
        &check_body_against(&dir, &base, body),
        "its end, by_design 2026-02-30, is no day of the calendar",
    );
}

#[test]
fn a_changed_end_of_an_exception_of_the_base_needs_its_approval() {
    // Issue #229: an exception of the base that gets another end is approved as a new one is.
    let dir = repo("changed-end");
    let text = GRAPH.replace("issue = 187", "issue = 241");
    write(&dir, "tests/graph-baseline.toml", &text);
    fails_with(
        &check_with_body(&dir, ""),
        "tea_b_kept.x::Msg::Key of tests/graph-baseline.toml has the end issue 241, and the base has issue 187",
    );
    passes(&check_with_body(
        &dir,
        "Exception approved: tea_b_kept.x::Msg::Key",
    ));
    let text = GRAPH.replace("reason = \"input\"", "reason = \"the input\"");
    write(&dir, "tests/graph-baseline.toml", &text);
    passes(&check_with_body(&dir, ""));
}

#[test]
fn the_count_of_the_exceptions_rises_only_by_the_approved_ones() {
    // Issue #229: `governance_exceptions` only goes down, but for each approved new exception.
    let dir = repo("count");
    let base = GRAPH.replace("tea_b = 2\n", "tea_b = 2\ngovernance_exceptions = 1\n");
    write(&dir, "tests/graph-baseline.toml", &base);
    commit(&dir, "count");
    let text = format!("{base}\"x::Msg::Paste\" = {{ reason = \"input\", issue = 240 }}\n")
        .replace("governance_exceptions = 1", "governance_exceptions = 2");
    write(&dir, "tests/graph-baseline.toml", &text);
    let out = Command::new("sh")
        .arg(SCRIPT)
        .args(["--base", "HEAD"])
        .current_dir(&dir)
        .env("PR_BODY", "Exception approved: tea_b_kept.x::Msg::Paste")
        .output()
        .unwrap();
    passes(&out);
    write(
        &dir,
        "tests/graph-baseline.toml",
        &text.replace("governance_exceptions = 2", "governance_exceptions = 3"),
    );
    let out = Command::new("sh")
        .arg(SCRIPT)
        .args(["--base", "HEAD"])
        .current_dir(&dir)
        .env("PR_BODY", "Exception approved: tea_b_kept.x::Msg::Paste")
        .output()
        .unwrap();
    fails_with(
        &out,
        "`governance_exceptions` of tests/graph-baseline.toml is 3, above 1 at the base and its 1 approved new exceptions",
    );
}

#[test]
fn the_body_of_the_pull_request_comes_from_a_file_too() {
    // Issue #229: by hand, `--body <file>` gives the body that CI gives in `PR_BODY`.
    let dir = repo("body-file");
    let text = format!("{GRAPH}\"x::Msg::Paste\" = {{ reason = \"input\", issue = 240 }}\n");
    write(&dir, "tests/graph-baseline.toml", &text);
    write(
        &dir,
        "body.md",
        "Exception approved: tea_b_kept.x::Msg::Paste\n",
    );
    let base = git(&dir, &["rev-list", "--max-parents=0", "HEAD"]);
    let out = Command::new("sh")
        .arg(SCRIPT)
        .args(["--base", &base, "--body", "body.md"])
        .current_dir(&dir)
        .output()
        .unwrap();
    passes(&out);
}

#[test]
fn the_item_of_a_new_number_is_its_start() {
    // Issue #229: a new key of a new check starts with its number and its item of [numbers]; the
    // item of a number of the base is no new exception either.
    let dir = repo("numbers");
    let text = GRAPH.replace("tea_b = 2\n", "tea_b = 2\ntea_c = 9\n")
        + "\n[numbers]\ntea_c = { reason = \"new\", issue = 240 }\ngraph_a = { reason = \"a\", issue = 241 }\n";
    write(&dir, "tests/graph-baseline.toml", &text);
    passes(&check_with_body(&dir, ""));
    commit(&dir, "numbers");
    let text = text.replace(
        "graph_a = { reason = \"a\", issue = 241 }\n",
        "graph_a = { reason = \"a\", issue = 241 }\ntea_b = { reason = \"b\", issue = 242 }\n",
    );
    write(&dir, "tests/graph-baseline.toml", &text);
    let out = check_against(&dir, "HEAD");
    fails_with(
        &out,
        "numbers.tea_b of tests/graph-baseline.toml is a named exception that the base does not have",
    );
    let text = GRAPH.replace("tea_b = 2\n", "tea_b = 2\ntea_c = 9\ntea_d = 3\n")
        + "\n[numbers]\ntea_c = { reason = \"new\", issue = 240 }\ngraph_a = { reason = \"a\", issue = 241 }\ntea_d = { reason = \"d\", issue = 243 }\n";
    write(&dir, "tests/graph-baseline.toml", &text);
    passes(&check_against(&dir, "HEAD"));
}

/// The graph baseline of a base that knows the exceptions of #229: the count, and the item of each
/// number above 0.
const GRAPH_229: &str = "# The graph.\ngraph_a = 5\ntea_b = 2\ngovernance_exceptions = 3\n\n[numbers]\ngraph_a = { reason = \"a\", issue = 187 }\ntea_b = { reason = \"b\", issue = 187 }\n\n[tea_b_kept]\n\"x::Msg::Key\" = { reason = \"input\", issue = 187 }\n";

/// A repository whose base knows the exceptions of #229: it has their check.
fn repo_229(name: &str) -> PathBuf {
    repo_with(
        name,
        &[
            ("tests/graph-baseline.toml", GRAPH_229),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    )
}

#[test]
fn a_new_table_of_exceptions_needs_its_approval() {
    // Issue #229: once the base knows the exceptions, the names of a new table are new exceptions
    // too: no list comes in silently beside the old ones.
    let dir = repo_229("sneaky");
    let with = |end: &str| {
        GRAPH_229.replace("governance_exceptions = 3", "governance_exceptions = 4")
            + &format!("\n[sneaky_list]\n\"src/x.rs\" = {{ reason = \"x\", {end} }}\n")
    };
    write(&dir, "tests/graph-baseline.toml", &with("issue = 187"));
    fails_with(
        &check_with_body(&dir, ""),
        "sneaky_list.src/x.rs of tests/graph-baseline.toml is a named exception that the base does not have",
    );
    let body = "Exception approved: sneaky_list.src/x.rs";
    fails_with(
        &check_with_body(&dir, body),
        "its end, issue 187, is not new",
    );
    write(&dir, "tests/graph-baseline.toml", &with("issue = 240"));
    passes(&check_with_body(&dir, body));
}

#[test]
fn the_item_of_a_new_number_needs_its_approval_once_the_base_knows_exceptions() {
    // Issue #229: a new check starts with its number, and the item of that number is a new
    // exception that the count takes in only approved.
    let dir = repo_229("new-number");
    let text = GRAPH_229
        .replace("tea_b = 2\n", "tea_b = 2\ntea_c = 9\n")
        .replace("governance_exceptions = 3", "governance_exceptions = 4")
        .replace(
            "[tea_b_kept]",
            "tea_c = { reason = \"c\", issue = 240 }\n\n[tea_b_kept]",
        );
    write(&dir, "tests/graph-baseline.toml", &text);
    fails_with(
        &check_with_body(&dir, ""),
        "numbers.tea_c of tests/graph-baseline.toml is a named exception that the base does not have",
    );
    passes(&check_with_body(&dir, "Exception approved: numbers.tea_c"));
}

#[test]
fn a_date_of_approval_after_the_head_fails() {
    // Issue #229: a date of approval is not later than the day after the head commit.
    let dir = repo("future");
    let text = format!(
        "{GRAPH}\"x::Msg::Paste\" = {{ reason = \"input\", by_design = \"2999-01-01\" }}\n"
    );
    write(&dir, "tests/graph-baseline.toml", &text);
    fails_with(
        &check_with_body(&dir, "Exception approved: tea_b_kept.x::Msg::Paste"),
        "its end, by_design 2999-01-01, is after the day of the head",
    );
}

#[test]
fn an_end_in_the_text_of_a_reason_is_no_end() {
    // Issue #229: the check reads the end of an item, not a text in its reason.
    let decoy = GRAPH.replace(
        "reason = \"input\"",
        "reason = \"input, issue = 240, by_design = \\\"x\\\"\"",
    );
    let dir = repo_with("decoy", &[("tests/graph-baseline.toml", &decoy)]);
    passes(&check_with_body(&dir, ""));
    write(
        &dir,
        "tests/graph-baseline.toml",
        &decoy.replace("issue = 187", "issue = 241"),
    );
    fails_with(
        &check_with_body(&dir, ""),
        "tea_b_kept.x::Msg::Key of tests/graph-baseline.toml has the end issue 241, and the base has issue 187",
    );
    let dir = repo("decoy-new");
    let text =
        format!("{GRAPH}\"x::Msg::Paste\" = {{ reason = \"a, issue = 187,\", issue = 241 }}\n");
    write(&dir, "tests/graph-baseline.toml", &text);
    passes(&check_with_body(
        &dir,
        "Exception approved: tea_b_kept.x::Msg::Paste",
    ));
}

#[test]
fn an_approval_is_a_line_or_an_item_of_a_list_outside_code() {
    // Issue #229: the line may be an item of a list; a line in a block of code approves nothing;
    // CI shows the approved names in the summary of the job.
    let dir = repo("bullet");
    let text = format!("{GRAPH}\"x::Msg::Paste\" = {{ reason = \"input\", issue = 240 }}\n");
    write(&dir, "tests/graph-baseline.toml", &text);
    passes(&check_with_body(
        &dir,
        "## Exceptions\n\n- Exception approved: `tea_b_kept.x::Msg::Paste`\n",
    ));
    fails_with(
        &check_with_body(
            &dir,
            "```\nException approved: tea_b_kept.x::Msg::Paste\n```\n",
        ),
        "is a named exception that the base does not have",
    );
    let summary = dir.join("summary.md");
    let base = git(&dir, &["rev-list", "--max-parents=0", "HEAD"]);
    let out = Command::new("sh")
        .arg(SCRIPT)
        .args(["--base", &base])
        .current_dir(&dir)
        .env("PR_BODY", "Exception approved: tea_b_kept.x::Msg::Paste")
        .env("GITHUB_STEP_SUMMARY", &summary)
        .output()
        .unwrap();
    passes(&out);
    let shown = fs::read_to_string(&summary).unwrap();
    assert!(shown.contains("`tea_b_kept.x::Msg::Paste`"), "{shown}");
}

#[test]
fn a_pull_request_that_closes_an_issue_of_an_exception_fails() {
    // Issue #229: the issue of an exception closes only with its last exception.
    let dir = repo("closes");
    fails_with(
        &check_with_body(&dir, "Text.\nCloses #187\n"),
        "the pull request closes #187, and exceptions still name it: tea_b_kept.x::Msg::Key of tests/graph-baseline.toml",
    );
    fails_with(&check_with_body(&dir, "fixes: #187"), "closes #187");
    passes(&check_with_body(
        &dir,
        "Closes #188. Disclosed #187.\n```\nCloses #187\n```\n",
    ));
}

#[test]
fn an_end_in_a_literal_string_of_a_reason_is_no_end() {
    // Issue #229: a reason in single quotes, a literal string of TOML, holds no end either.
    let decoy = GRAPH.replace(
        "{ reason = \"input\", issue = 187 }",
        "{ reason = 'input, issue = 5, see', by_design = \"2026-01-01\" }",
    );
    let dir = repo_with("literal", &[("tests/graph-baseline.toml", &decoy)]);
    passes(&check_with_body(&dir, ""));
    write(
        &dir,
        "tests/graph-baseline.toml",
        &decoy.replace("2026-01-01", "2026-01-02"),
    );
    fails_with(
        &check_with_body(&dir, ""),
        "tea_b_kept.x::Msg::Key of tests/graph-baseline.toml has the end by_design 2026-01-02, and the base has by_design 2026-01-01",
    );
}
