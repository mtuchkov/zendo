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
//! commit of the repository and the day after the head, in UTC, after the date that it
//! replaces.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};
use zendo_test_support::test_folder;

fn script() -> PathBuf {
    zendo_checks::at(".githooks/baseline-check.sh")
}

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
        .arg(script())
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
        .arg(script())
        .args(["--base", "HEAD"])
        .current_dir(&dir)
        .output()
        .unwrap();
    passes(&out);
    let out = Command::new("sh")
        .arg(script())
        .args(["--base", "no-such-rev"])
        .current_dir(&dir)
        .output()
        .unwrap();
    fails_with(&out, "no-such-rev is no commit");
    let out = Command::new("sh")
        .arg(script())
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
        .arg(script())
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
    for entry in fs::read_dir(zendo_checks::at(dir)).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if zendo_checks::at(&path).is_dir() {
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
    let root = zendo_checks::root();
    let mut found = Vec::new();
    baseline_files(&root.join("tests"), root, &mut found);
    found.sort();
    let out = Command::new("sh")
        .arg(script())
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
        .arg(script())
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
fn a_new_program_with_the_date_of_the_base_in_the_window_fails() {
    // Issues #229 and #293: a program that the base did not name needs a new end. The date of the
    // base is in the window of a date of approval, and it is still no new date.
    let list = PROGRAMS.replace("2026-11-20", "2026-01-05");
    let extra = [
        ("tests/lists-baseline.toml", list.as_str()),
        ("src/a/out.rs", OUT),
        ("tests/governance/exceptions.rs", "// #229\n"),
    ];
    let dir = repo_on("same-date", &extra, Some("2026-01-01T12:00:00Z"));
    let base = git(&dir, &["rev-parse", "HEAD"]);
    let body = "Exception approved: external_programs.src/a/out.rs";
    let widened = list.replace("\"aplay\"]", "\"aplay\", \"pw-cat\"]");
    write(&dir, "tests/lists-baseline.toml", &widened);
    commit_on(&dir, "widened", "2026-01-10T12:00:00Z");
    fails_with(
        &check_body_against(&dir, &base, body),
        "its end, by_design 2026-01-05, is not new",
    );
    let dated = widened.replace("2026-01-05", "2026-01-09");
    write(&dir, "tests/lists-baseline.toml", &dated);
    commit_on(&dir, "dated", "2026-01-10T13:00:00Z");
    passes(&check_body_against(&dir, &base, body));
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
    // Another reason is a change of the exception too (defect found in the review of #363, R-2):
    // the user approves it, and its end stays (review round 3, F-1).
    let text = GRAPH.replace("reason = \"input\"", "reason = \"the input\"");
    write(&dir, "tests/graph-baseline.toml", &text);
    fails_with(
        &check_with_body(&dir, ""),
        "tea_b_kept.x::Msg::Key of tests/graph-baseline.toml has the reason \"the input\", and the base has \"input\"",
    );
    passes(&check_with_body(
        &dir,
        "Exception approved: tea_b_kept.x::Msg::Key",
    ));
}

#[test]
fn a_number_that_goes_down_with_another_reason_needs_no_line() {
    // #363, review round 3, F-1: a number has its own gate, it does not rise; the burn-down of a
    // number rewords the reason of its item in [numbers] with no line, as `parent_doors` 4 to 3
    // did in 4758d02c.
    let dir = repo_229("burn-down");
    let text = GRAPH_229
        .replace("tea_b = 2\n", "tea_b = 1\n")
        .replace("reason = \"b\"", "reason = \"b, one left\"");
    write(&dir, "tests/graph-baseline.toml", &text);
    passes(&check_with_body(&dir, ""));
    // A field more is a change of the item, which the user approves (review round 4, N-2).
    let field = text.replace(
        "tea_b = { reason = \"b, one left\", issue = 187 }",
        "tea_b = { reason = \"b, one left\", issue = 187, scope = \"x\" }",
    );
    write(&dir, "tests/graph-baseline.toml", &field);
    fails_with(
        &check_with_body(&dir, ""),
        "numbers.tea_b of tests/graph-baseline.toml has the fields",
    );
    passes(&check_with_body(&dir, "Exception approved: numbers.tea_b"));
    // Its end is a change that the user approves, as in each table.
    let text = text.replace(
        "tea_b = { reason = \"b, one left\", issue = 187 }",
        "tea_b = { reason = \"b, one left\", issue = 240 }",
    );
    write(&dir, "tests/graph-baseline.toml", &text);
    fails_with(
        &check_with_body(&dir, ""),
        "numbers.tea_b of tests/graph-baseline.toml has the end issue 240, and the base has issue 187",
    );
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
        .arg(script())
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
        .arg(script())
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
        .arg(script())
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

// ADR 0049: the checks live in the crate `crates/zendo-checks`. A base whose checks are there
// knows their keys, so a key that its tests name is strict at 0, and it knows the exceptions of
// #229, so a new table is a new exception.
#[test]
fn a_base_with_the_checks_in_their_crate_knows_their_keys_and_exceptions() {
    let checks = "crates/zendo-checks/tests/governance";
    let dir = repo_with(
        "checks-crate",
        &[
            ("tests/graph-baseline.toml", GRAPH_229),
            (&format!("{checks}/exceptions.rs"), "// #229\n"),
            (&format!("{checks}/check.rs"), TESTS),
        ],
    );
    git(&dir, &["rm", "-q", "tests/governance/check.rs"]);
    commit(&dir, "the checks in their crate");
    let base = git(&dir, &["rev-parse", "HEAD"]);
    write(
        &dir,
        "tests/core-baseline.toml",
        "# The core.\nold_pattern = 3\ngone = 1\n",
    );
    fails_with(
        &check_against(&dir, &base),
        "`gone` of tests/core-baseline.toml is 1, and the base had no line: it was strict at 0",
    );
    write(&dir, "tests/core-baseline.toml", CORE);
    let sneaky = GRAPH_229.replace("governance_exceptions = 3", "governance_exceptions = 4")
        + "\n[sneaky_list]\n\"src/x.rs\" = { reason = \"x\", issue = 240 }\n";
    write(&dir, "tests/graph-baseline.toml", &sneaky);
    fails_with(
        &check_body_against(&dir, &base, ""),
        "sneaky_list.src/x.rs of tests/graph-baseline.toml is a named exception that the base does not have",
    );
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
        .arg(script())
        .args(["--base", &base])
        .current_dir(&dir)
        .env("PR_BODY", "Exception approved: tea_b_kept.x::Msg::Paste")
        .env("GITHUB_STEP_SUMMARY", &summary)
        .output()
        .unwrap();
    passes(&out);
    let shown = fs::read_to_string(zendo_checks::at(&summary)).unwrap();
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

/// The list of the files that start a program at the base, as `tests/lists-baseline.toml` keeps
/// it (AGENTS.md, Auto approve).
const PROGRAMS: &str = "# The lists.\n[external_programs]\n\"src/a/out.rs\" = { programs = [\"paplay\", \"aplay\"], reason = \"the sound\", by_design = \"2026-11-20\" }\n";

/// The file of the base that starts the programs of `PROGRAMS`.
const OUT: &str = "//! The output.\nfn start() {\n    Command::new(\"paplay\");\n    Command::new(\"aplay\");\n}\n\nfn other() {\n    let a = 1;\n    let b = 2;\n    let c = a + b;\n}\n";

/// A repository whose base knows the exceptions of #229 and has the list `PROGRAMS` with its file.
fn repo_programs(name: &str) -> PathBuf {
    repo_with(
        name,
        &[
            ("tests/lists-baseline.toml", PROGRAMS),
            ("src/a/out.rs", OUT),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    )
}

/// Moves `src/a/out.rs` of `dir` to `src/b/out.rs` with git, writes the list `list`, and commits.
fn move_out(dir: &Path, list: &str) {
    fs::create_dir_all(dir.join("src/b")).unwrap();
    git(dir, &["mv", "src/a/out.rs", "src/b/out.rs"]);
    write(dir, "tests/lists-baseline.toml", list);
    commit(dir, "move");
}

#[test]
fn a_moved_file_of_external_programs_keeps_its_item_with_no_approval() {
    // AGENTS.md, Auto approve: a rename or a move of a file of [external_programs] that starts the
    // same programs needs no question; its key follows the file, which git sees renamed.
    let dir = repo_programs("moved");
    move_out(&dir, &PROGRAMS.replace("src/a/out.rs", "src/b/out.rs"));
    let out = check_with_body(&dir, "");
    passes(&out);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("external_programs.src/b/out.rs of tests/lists-baseline.toml follows the move of src/a/out.rs"),
        "{text}"
    );
}

#[test]
fn a_moved_file_of_external_programs_with_a_new_program_needs_its_approval() {
    // AGENTS.md, Code: a new program needs the approval of the user, also in a moved file.
    let dir = repo_programs("moved-new-program");
    let list = PROGRAMS
        .replace("src/a/out.rs", "src/b/out.rs")
        .replace("\"aplay\"]", "\"aplay\", \"pw-cat\"]");
    move_out(&dir, &list);
    fails_with(
        &check_with_body(&dir, ""),
        "external_programs.src/b/out.rs of tests/lists-baseline.toml is a named exception that the base does not have",
    );
}

#[test]
fn a_new_file_of_external_programs_in_place_of_an_old_one_needs_its_approval() {
    // #229: a file that git does not see renamed from the file of an item is a new exception,
    // also with the programs of the item that it replaces.
    let dir = repo_programs("replaced");
    fs::remove_file(dir.join("src/a/out.rs")).unwrap();
    write(
        &dir,
        "src/b/out.rs",
        "fn play() {\n    Command::new(\"paplay\").spawn();\n}\n",
    );
    write(
        &dir,
        "tests/lists-baseline.toml",
        &PROGRAMS.replace("src/a/out.rs", "src/b/out.rs"),
    );
    commit(&dir, "replace");
    fails_with(
        &check_with_body(&dir, ""),
        "external_programs.src/b/out.rs of tests/lists-baseline.toml is a named exception that the base does not have",
    );
}

#[test]
fn a_moved_file_whose_old_item_stays_or_whose_end_changes_needs_its_approval() {
    // AGENTS.md, Auto approve: only the key follows the file; a second item or another end is
    // a new exception of #229.
    let named = "external_programs.src/b/out.rs of tests/lists-baseline.toml is a named exception that the base does not have";
    let dir = repo_programs("moved-kept");
    let both = PROGRAMS.to_string()
        + &PROGRAMS
            .lines()
            .last()
            .unwrap()
            .replace("src/a/out.rs", "src/b/out.rs")
        + "\n";
    move_out(&dir, &both);
    fails_with(&check_with_body(&dir, ""), named);
    let dir = repo_programs("moved-end");
    let list = PROGRAMS
        .replace("src/a/out.rs", "src/b/out.rs")
        .replace("2026-11-20", "2026-11-21");
    move_out(&dir, &list);
    fails_with(&check_with_body(&dir, ""), named);
}

#[test]
fn a_file_of_external_programs_with_a_new_program_in_place_needs_its_approval() {
    // AGENTS.md, Code: a program that the item of a file does not name needs the approval of the
    // user, also when the item stays in its place; the same programs, written with other blanks,
    // need none.
    let dir = repo_programs("widened");
    let widened = PROGRAMS.replace("\"aplay\"]", "\"aplay\", \"pw-cat\"]");
    write(&dir, "tests/lists-baseline.toml", &widened);
    let named = "external_programs.src/a/out.rs of tests/lists-baseline.toml has the programs [\"paplay\", \"aplay\", \"pw-cat\"], and the base has [\"paplay\", \"aplay\"]";
    fails_with(&check_with_body(&dir, ""), named);
    let body = "Exception approved: external_programs.src/a/out.rs";
    fails_with(
        &check_with_body(&dir, body),
        "its end, by_design 2026-11-20, is not new",
    );
    let today = date_of(&dir, "HEAD");
    write(
        &dir,
        "tests/lists-baseline.toml",
        &widened.replace("2026-11-20", &today),
    );
    passes(&check_with_body(&dir, body));
    // The programs are a set: other blanks, quotes or order, or fewer programs, need no line.
    for programs in [
        "[ \"paplay\",\"aplay\" ]",
        "['aplay', \"paplay\"]",
        "[\"paplay\"]",
        "[]",
    ] {
        write(
            &dir,
            "tests/lists-baseline.toml",
            &PROGRAMS.replace("[\"paplay\", \"aplay\"]", programs),
        );
        passes(&check_with_body(&dir, ""));
    }
}

#[test]
fn a_string_of_many_lines_in_a_baseline_cannot_be_read() {
    // The check reads each item on one line: a string in triple quotes, which TOML lets run over
    // many lines, would hide its text from the check.
    for (name, quotes) in [("basic-triple", "\"\"\""), ("literal-triple", "'''")] {
        let dir = repo_programs(name);
        let text = PROGRAMS.replace("\"the sound\"", &format!("{quotes}the sound{quotes}"));
        write(&dir, "tests/lists-baseline.toml", &text);
        fails_with(
            &check_with_body(&dir, ""),
            "line 3 of tests/lists-baseline.toml: the check cannot read it",
        );
    }
}

#[test]
fn a_quoted_key_in_an_item_cannot_be_read() {
    // The check finds the programs, the reason and the end of an item by their bare keys: a key in
    // quotes, which TOML reads as the same key, would hide a new program from the check.
    let widened = "programs = [\"paplay\", \"aplay\", \"curl\"]";
    for (name, key) in [
        ("quoted-in-place", "\"programs\""),
        ("literal-in-place", "'programs'"),
    ] {
        let dir = repo_programs(name);
        let text = PROGRAMS.replace(
            "programs = [\"paplay\", \"aplay\"]",
            &widened.replace("programs", key),
        );
        write(&dir, "tests/lists-baseline.toml", &text);
        fails_with(
            &check_with_body(&dir, ""),
            "line 3 of tests/lists-baseline.toml: the check cannot read it",
        );
    }
    let dir = repo_programs("quoted-moved");
    let moved = PROGRAMS.replace("src/a/out.rs", "src/b/out.rs").replace(
        "programs = [\"paplay\", \"aplay\"]",
        &widened.replace("programs", "\"programs\""),
    );
    move_out(&dir, &moved);
    fails_with(
        &check_with_body(&dir, ""),
        "line 3 of tests/lists-baseline.toml: the check cannot read it",
    );
}

#[test]
fn a_nested_table_in_an_item_cannot_be_read() {
    // The check takes the first field of each key on the line: a table inside the item, before
    // the field of the item, would hide its programs from the check.
    let line = "programs = [\"paplay\", \"aplay\"]";
    let wider = "programs = [\"paplay\", \"aplay\", \"curl\"]";
    for (name, nested) in [
        ("nested-table", format!("x = {{ {line} }}, {wider}")),
        ("nested-array", format!("x = [{{ {line} }}], {wider}")),
    ] {
        let dir = repo_programs(name);
        write(
            &dir,
            "tests/lists-baseline.toml",
            &PROGRAMS.replace(line, &nested),
        );
        fails_with(
            &check_with_body(&dir, ""),
            "line 3 of tests/lists-baseline.toml: the check cannot read it",
        );
    }
    let dir = repo_programs("nested-moved");
    let moved = PROGRAMS
        .replace("src/a/out.rs", "src/b/out.rs")
        .replace(line, &format!("x = {{ {line} }}, {wider}"));
    move_out(&dir, &moved);
    fails_with(
        &check_with_body(&dir, ""),
        "line 3 of tests/lists-baseline.toml: the check cannot read it",
    );
}

#[test]
fn a_program_by_its_path_that_the_base_holds_needs_no_line_again() {
    // AGENTS.md, Code: the check external_programs.rs takes a program by its path too; an
    // item of the base that names one passes unchanged, and only a new path needs the line.
    let open = PROGRAMS.replace("[\"paplay\", \"aplay\"]", "[\"/usr/bin/open\"]");
    let dir = repo_with(
        "path-held",
        &[
            ("tests/lists-baseline.toml", &open),
            ("src/a/out.rs", OUT),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    );
    write(&dir, "src/a/other.rs", "fn other() {}\n");
    passes(&check_with_body(&dir, ""));
    write(
        &dir,
        "tests/lists-baseline.toml",
        &open.replace("\"/usr/bin/open\"]", "\"/usr/bin/open\", \"/usr/bin/x\"]"),
    );
    fails_with(
        &check_with_body(&dir, ""),
        "external_programs.src/a/out.rs of tests/lists-baseline.toml has the programs [\"/usr/bin/open\", \"/usr/bin/x\"]",
    );
}

#[test]
fn a_program_with_a_blank_a_quote_or_a_comma_in_its_name_is_new() {
    // AGENTS.md, Code: each program is one string of the list; a name that differs from the names
    // of the base only in a blank, a quote or a comma, or an empty name, is a new program, which
    // the user approves.
    let named = "external_programs.src/a/out.rs of tests/lists-baseline.toml has the programs";
    for (name, programs) in [
        ("name-blank", "[\"paplay\", \"pa play\"]"),
        ("name-quote", "[\"paplay\", \"pa'play\"]"),
        ("name-escape", "[\"paplay\", \"pa\\\"play\"]"),
        ("name-comma", "[\"paplay,aplay\"]"),
        ("name-empty", "[\"paplay\", \"\"]"),
    ] {
        let dir = repo_programs(name);
        write(
            &dir,
            "tests/lists-baseline.toml",
            &PROGRAMS.replace("[\"paplay\", \"aplay\"]", programs),
        );
        fails_with(&check_with_body(&dir, ""), named);
    }
    let dir = repo_programs("name-moved");
    let moved = PROGRAMS
        .replace("src/a/out.rs", "src/b/out.rs")
        .replace("[\"paplay\", \"aplay\"]", "[\"pa play\"]");
    move_out(&dir, &moved);
    fails_with(
        &check_with_body(&dir, ""),
        "external_programs.src/b/out.rs of tests/lists-baseline.toml is a named exception that the base does not have",
    );
}

#[test]
fn a_moved_file_of_external_programs_keeps_its_item_with_the_same_or_fewer_programs() {
    // AGENTS.md, Auto approve and Code: the programs are a set; a move that names them in another
    // order or with other quotes, or that names fewer, starts no program that the user did not
    // approve.
    let moved = PROGRAMS.replace("src/a/out.rs", "src/b/out.rs");
    let follows = "external_programs.src/b/out.rs of tests/lists-baseline.toml follows the move of src/a/out.rs";
    for (name, programs) in [
        ("moved-reordered", "[\"aplay\", 'paplay']"),
        ("moved-narrower", "[\"paplay\"]"),
    ] {
        let dir = repo_programs(name);
        move_out(&dir, &moved.replace("[\"paplay\", \"aplay\"]", programs));
        let out = check_with_body(&dir, "");
        passes(&out);
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains(follows), "{name}: {text}");
    }
}

#[test]
fn a_moved_file_of_external_programs_with_another_reason_needs_its_approval() {
    // AGENTS.md, Auto approve: only the key follows the file; another reason is a change of the
    // item, which the user approves.
    let dir = repo_programs("moved-reason");
    let moved = PROGRAMS.replace("src/a/out.rs", "src/b/out.rs");
    move_out(&dir, &moved.replace("the sound", "the sound and more"));
    fails_with(
        &check_with_body(&dir, ""),
        "external_programs.src/b/out.rs of tests/lists-baseline.toml is a named exception that the base does not have",
    );
}

/// The list of the files that write the files of zendo at the base, a list of files with a reason
/// other than [external_programs].
const OWN: &str = "# The lists.\n[own_writes]\n\"src/a/out.rs\" = { reason = \"the sound\", by_design = \"2026-11-20\" }\n";

/// A repository whose base knows the exceptions of #229 and has the list `OWN` with its file.
fn repo_own(name: &str) -> PathBuf {
    repo_with(
        name,
        &[
            ("tests/lists-baseline.toml", OWN),
            ("src/a/out.rs", OUT),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    )
}

#[test]
fn a_moved_file_of_another_list_keeps_its_item_with_no_approval() {
    // #363, gate of the move of a pillar: the key of an item of any list of files with a reason
    // follows a move of its file, as in [external_programs], when the reason and the end stay.
    let dir = repo_own("moved-own-writes");
    move_out(&dir, &OWN.replace("src/a/out.rs", "src/b/out.rs"));
    let out = check_with_body(&dir, "");
    passes(&out);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains(
            "own_writes.src/b/out.rs of tests/lists-baseline.toml follows the move of src/a/out.rs"
        ),
        "{text}"
    );
    // The file is in two lists: each item follows its own move.
    let both = "# The lists.\n[external_programs]\n\"src/a/out.rs\" = { programs = [], reason = \"the sound\", by_design = \"2026-11-20\" }\n\n[own_writes]\n\"src/a/out.rs\" = { reason = \"the sound\", by_design = \"2026-11-20\" }\n";
    let dir = repo_with(
        "moved-both-lists",
        &[
            ("tests/lists-baseline.toml", both),
            ("src/a/out.rs", OUT),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    );
    move_out(&dir, &both.replace("src/a/out.rs", "src/b/out.rs"));
    let out = check_with_body(&dir, "");
    passes(&out);
    let text = String::from_utf8_lossy(&out.stdout);
    for table in ["external_programs", "own_writes"] {
        assert!(
            text.contains(&format!(
                "{table}.src/b/out.rs of tests/lists-baseline.toml follows the move of src/a/out.rs"
            )),
            "{text}"
        );
    }
}

#[test]
fn a_moved_file_of_another_list_with_another_reason_or_end_needs_its_approval() {
    // #363: only the key follows the file; another reason or another end is a change of the item,
    // which the user approves (#229).
    let named = "own_writes.src/b/out.rs of tests/lists-baseline.toml is a named exception that the base does not have";
    let moved = OWN.replace("src/a/out.rs", "src/b/out.rs");
    let dir = repo_own("moved-own-reason");
    move_out(&dir, &moved.replace("the sound", "the sound and more"));
    fails_with(&check_with_body(&dir, ""), named);
    let dir = repo_own("moved-own-end");
    move_out(&dir, &moved.replace("2026-11-20", "2026-11-21"));
    fails_with(&check_with_body(&dir, ""), named);
}

/// The list of the files that write the files of zendo at the base, with a folder `src/a/`.
const OWN_FOLDER: &str = "# The lists.\n[rename_writes]\n\"src/a/\" = { reason = \"the sync\", by_design = \"2026-11-20\" }\n";

/// A repository whose base knows the exceptions of #229 and has the list `OWN_FOLDER` with two
/// files in its folder.
fn repo_folder(name: &str) -> PathBuf {
    repo_with(
        name,
        &[
            ("tests/lists-baseline.toml", OWN_FOLDER),
            ("src/a/out.rs", OUT),
            ("src/a/deep/more.rs", &OUT.replace("output", "more output")),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    )
}

/// Moves the folder `src/a` of `dir` to `crates/c/src/a` with git, writes the list with the new
/// folder, and commits.
fn move_folder(dir: &Path) {
    fs::create_dir_all(dir.join("crates/c/src")).unwrap();
    git(dir, &["mv", "src/a", "crates/c/src/a"]);
    write(
        dir,
        "tests/lists-baseline.toml",
        &OWN_FOLDER.replace("src/a/", "crates/c/src/a/"),
    );
}

#[test]
fn a_moved_folder_of_a_list_keeps_its_item_with_no_approval() {
    // AGENTS.md, Auto approve; ADR 0049: the key of a folder of a list follows the move of the
    // folder, when git sees each of its files renamed to the same place in the new folder and the
    // new folder has no other file.
    let dir = repo_folder("moved-folder");
    move_folder(&dir);
    commit(&dir, "move");
    let out = check_with_body(&dir, "");
    passes(&out);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains(
            "rename_writes.crates/c/src/a/ of tests/lists-baseline.toml follows the move of src/a/"
        ),
        "{text}"
    );
}

#[test]
fn a_moved_folder_with_a_new_or_a_left_file_needs_its_approval() {
    // AGENTS.md, Auto approve; ADR 0049: a folder that gets a new file, or that leaves a file of
    // the base behind, is no move of the folder: its item is a new exception (#229).
    let named = "rename_writes.crates/c/src/a/ of tests/lists-baseline.toml is a named exception that the base does not have";
    let dir = repo_folder("moved-folder-new-file");
    move_folder(&dir);
    write(&dir, "crates/c/src/a/new.rs", "fn new() {}\n");
    commit(&dir, "move");
    fails_with(&check_with_body(&dir, ""), named);
    let dir = repo_folder("moved-folder-left-file");
    move_folder(&dir);
    git(&dir, &["mv", "crates/c/src/a/deep/more.rs", "src/more.rs"]);
    commit(&dir, "move");
    fails_with(&check_with_body(&dir, ""), named);
}

#[test]
fn a_new_file_of_another_list_needs_its_approval() {
    // #229: an item of a list of files whose file git does not see renamed from the file of an
    // item of the base is a new exception.
    let dir = repo_own("new-own-writes");
    write(&dir, "src/c/new.rs", "fn new() {}\n");
    write(
        &dir,
        "tests/lists-baseline.toml",
        &format!(
            "{OWN}\"src/c/new.rs\" = {{ reason = \"the sound\", by_design = \"2026-11-20\" }}\n"
        ),
    );
    commit(&dir, "new");
    fails_with(
        &check_with_body(&dir, ""),
        "own_writes.src/c/new.rs of tests/lists-baseline.toml is a named exception that the base does not have",
    );
}

/// The list of the system calls of a file at the base, a list of files with a set of calls.
const CALLS: &str = "# The lists.\n[system_calls]\n\"src/a/out.rs\" = { calls = [\"rustix::fs::OFlags\", \"rustix::fs::fcntl_getfl\"], reason = \"the output\", by_design = \"2026-11-20\" }\n";

/// A repository whose base knows the exceptions of #229 and has the list `CALLS` with its file.
fn repo_calls(name: &str) -> PathBuf {
    repo_with(
        name,
        &[
            ("tests/lists-baseline.toml", CALLS),
            ("src/a/out.rs", OUT),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    )
}

#[test]
fn a_moved_item_with_a_new_call_needs_its_approval() {
    // #363, review R-1: only the key follows the file; a call that the old item did not name is a
    // new exception, as a new program is (#229).
    let dir = repo_calls("moved-new-call");
    let list = CALLS.replace("src/a/out.rs", "src/b/out.rs").replace(
        "\"rustix::fs::fcntl_getfl\"]",
        "\"rustix::fs::fcntl_getfl\", \"rustix::fs::open\"]",
    );
    move_out(&dir, &list);
    fails_with(
        &check_with_body(&dir, ""),
        "system_calls.src/b/out.rs of tests/lists-baseline.toml is a named exception that the base does not have",
    );
}

#[test]
fn a_moved_item_with_fewer_calls_keeps_its_item_with_no_approval() {
    // #363, review R-1: the calls are a set that may shrink with the move, as the programs.
    let dir = repo_calls("moved-fewer-calls");
    let list = CALLS
        .replace("src/a/out.rs", "src/b/out.rs")
        .replace(", \"rustix::fs::fcntl_getfl\"]", "]");
    move_out(&dir, &list);
    let out = check_with_body(&dir, "");
    passes(&out);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("system_calls.src/b/out.rs of tests/lists-baseline.toml follows the move of src/a/out.rs"),
        "{text}"
    );
}

#[test]
fn a_moved_item_with_another_field_needs_its_approval() {
    // #363, review R-1: the whole item but its key, its programs and its calls stays as it was at
    // the base, also a field that a list adds later.
    let dir = repo_own("moved-new-field");
    let list = OWN
        .replace("src/a/out.rs", "src/b/out.rs")
        .replace(" }", ", scope = \"all\" }");
    move_out(&dir, &list);
    fails_with(
        &check_with_body(&dir, ""),
        "own_writes.src/b/out.rs of tests/lists-baseline.toml is a named exception that the base does not have",
    );
    // A blank more or less is no change.
    let dir = repo_own("moved-blanks");
    move_out(
        &dir,
        &OWN.replace("src/a/out.rs", "src/b/out.rs")
            .replace("{ reason = ", "{reason =  "),
    );
    passes(&check_with_body(&dir, ""));
}

#[test]
fn a_moved_file_whose_item_changes_its_list_needs_its_approval() {
    // #363, review R-4: the item follows the file only in its own list; an item of another list
    // at the new path is a new exception.
    let base = "# The lists.\n[own_writes]\n\"src/a/out.rs\" = { reason = \"the sound\", by_design = \"2026-11-20\" }\n\n[rename_writes]\n\"src/z.rs\" = { reason = \"a move\", by_design = \"2026-11-20\" }\n";
    let dir = repo_with(
        "moved-other-list",
        &[
            ("tests/lists-baseline.toml", base),
            ("src/a/out.rs", OUT),
            ("src/z.rs", "fn z() {}\n"),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    );
    let head = "# The lists.\n[own_writes]\n\n[rename_writes]\n\"src/b/out.rs\" = { reason = \"the sound\", by_design = \"2026-11-20\" }\n\"src/z.rs\" = { reason = \"a move\", by_design = \"2026-11-20\" }\n";
    move_out(&dir, head);
    fails_with(
        &check_with_body(&dir, ""),
        "rename_writes.src/b/out.rs of tests/lists-baseline.toml is a named exception that the base does not have",
    );
}

#[test]
fn a_held_item_with_another_reason_needs_its_approval() {
    // #229 (defect found in the review of #363, R-2): an item of any list that the base holds
    // changes its reason only with the approval of the user, as it changes its end.
    let dir = repo_own("held-reason");
    write(
        &dir,
        "tests/lists-baseline.toml",
        &OWN.replace("the sound", "another"),
    );
    commit(&dir, "reason");
    fails_with(
        &check_with_body(&dir, ""),
        "own_writes.src/a/out.rs of tests/lists-baseline.toml has the reason \"another\", and the base has \"the sound\"",
    );
}

#[test]
fn a_number_with_a_literal_reason_rewords_it_with_no_line() {
    // #363, review round 4, N-2: a reason in literal quotes is a reason too.
    let base = GRAPH_229.replace("tea_b = { reason = \"b\"", "tea_b = { reason = 'b'");
    let dir = repo_with(
        "burn-down-literal",
        &[
            ("tests/graph-baseline.toml", &base),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    );
    let text = base
        .replace("tea_b = 2\n", "tea_b = 1\n")
        .replace("reason = 'b'", "reason = 'b, one left'");
    write(&dir, "tests/graph-baseline.toml", &text);
    passes(&check_with_body(&dir, ""));
}

#[test]
fn a_held_item_that_drops_a_whole_list_needs_no_line() {
    // #363, review round 4, N-1: a program or a call that leaves needs no line, also when its
    // whole field leaves, as the first of two lists at the start of the item.
    let base = "# The lists.\n[system_calls]\n\"src/a/out.rs\" = { programs = [], calls = [\"rustix::fs::OFlags\"], reason = \"the output\", by_design = \"2026-11-20\" }\n";
    let dir = repo_with(
        "held-drop-list",
        &[
            ("tests/lists-baseline.toml", base),
            ("src/a/out.rs", OUT),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    );
    let dropped = base.replace("programs = [], ", "");
    write(&dir, "tests/lists-baseline.toml", &dropped);
    commit(&dir, "drop programs");
    passes(&check_with_body(&dir, ""));
    let dir = repo_calls("held-drop-calls");
    let dropped = CALLS.replace(
        "calls = [\"rustix::fs::OFlags\", \"rustix::fs::fcntl_getfl\"], ",
        "",
    );
    write(&dir, "tests/lists-baseline.toml", &dropped);
    commit(&dir, "drop calls");
    passes(&check_with_body(&dir, ""));
    // A whole list at the end of the item (review round 5, N5-2).
    let base = "# The lists.\n[system_calls]\n\"src/a/out.rs\" = { reason = \"the output\", by_design = \"2026-11-20\", calls = [] }\n";
    let dir = repo_with(
        "held-drop-last",
        &[
            ("tests/lists-baseline.toml", base),
            ("src/a/out.rs", OUT),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    );
    write(
        &dir,
        "tests/lists-baseline.toml",
        &base.replace(", calls = []", ""),
    );
    commit(&dir, "drop the last list");
    passes(&check_with_body(&dir, ""));
}

#[test]
fn the_commas_inside_a_string_are_its_text() {
    // #363, review round 5, N5-1: only the separators of a field that leaves the comparison go;
    // the commas of the text of a string stay, on a move and in place.
    // Each pair of a comma with another comma or a brace is text (wrap-up review, W-1).
    let pairs = [
        ("moved-commas", "the sound,, here", "the sound, here"),
        ("moved-brace-comma", "the sound {, here", "the sound { here"),
        ("moved-comma-brace", "the sound ,} here", "the sound } here"),
    ];
    for (name, was, now) in pairs {
        let base = OWN.replace("the sound", was);
        let dir = repo_with(
            name,
            &[
                ("tests/lists-baseline.toml", &base),
                ("src/a/out.rs", OUT),
                ("tests/governance/exceptions.rs", "// #229\n"),
            ],
        );
        move_out(
            &dir,
            &base
                .replace("src/a/out.rs", "src/b/out.rs")
                .replace(was, now),
        );
        fails_with(
            &check_with_body(&dir, ""),
            "own_writes.src/b/out.rs of tests/lists-baseline.toml is a named exception that the base does not have",
        );
    }
    let base = OWN.replace(" }", ", note = \"a,,b\" }");
    let dir = repo_with(
        "held-commas",
        &[
            ("tests/lists-baseline.toml", &base),
            ("src/a/out.rs", OUT),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    );
    write(
        &dir,
        "tests/lists-baseline.toml",
        &base.replace("a,,b", "a,b"),
    );
    commit(&dir, "note");
    fails_with(
        &check_with_body(&dir, ""),
        "own_writes.src/a/out.rs of tests/lists-baseline.toml has the fields",
    );
}

#[test]
fn a_held_item_whose_reason_moves_needs_its_approval() {
    // #363, review round 4, N-3: in place as on a move, the fields keep their order as written,
    // also the place of the reason; its text alone is free in [numbers].
    let dir = repo_own("held-order");
    write(
        &dir,
        "tests/lists-baseline.toml",
        &OWN.replace(
            "{ reason = \"the sound\", by_design = \"2026-11-20\" }",
            "{ by_design = \"2026-11-20\", reason = \"the sound\" }",
        ),
    );
    commit(&dir, "order");
    fails_with(
        &check_with_body(&dir, ""),
        "own_writes.src/a/out.rs of tests/lists-baseline.toml has the fields",
    );
}

#[test]
fn a_held_item_with_a_new_field_needs_its_approval() {
    // #363, review round 3, F-4: in place as on a move, the rest of a held item stays as it is
    // written; a new field needs the line, and its end stays.
    let dir = repo_own("held-field");
    write(
        &dir,
        "tests/lists-baseline.toml",
        &OWN.replace(" }", ", scope = \"all\" }"),
    );
    commit(&dir, "field");
    fails_with(
        &check_with_body(&dir, ""),
        "own_writes.src/a/out.rs of tests/lists-baseline.toml has the fields",
    );
    passes(&check_with_body(
        &dir,
        "Exception approved: own_writes.src/a/out.rs",
    ));
}

#[test]
fn a_held_item_with_a_new_call_needs_its_approval_and_one_with_fewer_passes() {
    // #229 (defect found in the review of #363, R-2): the calls of an item that the base holds are
    // a set that may shrink with no line, as the programs; a new call needs the approval.
    let dir = repo_calls("held-new-call");
    let more = CALLS.replace(
        "\"rustix::fs::fcntl_getfl\"]",
        "\"rustix::fs::fcntl_getfl\", \"rustix::fs::open\"]",
    );
    write(&dir, "tests/lists-baseline.toml", &more);
    commit(&dir, "calls");
    fails_with(
        &check_with_body(&dir, ""),
        "system_calls.src/a/out.rs of tests/lists-baseline.toml has the calls",
    );
    let dir = repo_calls("held-fewer-calls");
    let fewer = CALLS.replace(", \"rustix::fs::fcntl_getfl\"]", "]");
    write(&dir, "tests/lists-baseline.toml", &fewer);
    commit(&dir, "calls");
    passes(&check_with_body(&dir, ""));
}

#[test]
fn a_moved_file_that_git_sees_less_than_90_percent_alike_needs_its_approval() {
    // AGENTS.md, Auto approve: a move keeps the file; git sees a rename at 90% of the file alike,
    // and a file that changed more with its move is a new file.
    let dir = repo_programs("moved-rewritten");
    fs::create_dir_all(dir.join("src/b")).unwrap();
    git(&dir, &["mv", "src/a/out.rs", "src/b/out.rs"]);
    write(
        &dir,
        "src/b/out.rs",
        &OUT.replace(
            "let a = 1;\n    let b = 2;\n    let c = a + b;",
            "let d = 4;\n    let e = 5;\n    let f = d * e;",
        ),
    );
    write(
        &dir,
        "tests/lists-baseline.toml",
        &PROGRAMS.replace("src/a/out.rs", "src/b/out.rs"),
    );
    commit(&dir, "move and rewrite");
    let base = git(&dir, &["rev-list", "--max-parents=0", "HEAD"]);
    let status = git(
        &dir,
        &["diff", "-M", "--name-status", &base, "HEAD", "--", "src"],
    );
    assert!(
        status.starts_with('R'),
        "git sees the rename at its default of 50%: {status}"
    );
    fails_with(
        &check_with_body(&dir, ""),
        "external_programs.src/b/out.rs of tests/lists-baseline.toml is a named exception that the base does not have",
    );
}

#[test]
fn a_key_of_the_base_above_0_leaves_the_gate_into_the_table_of_information() {
    // ADR 0048: a key that the table `[information]` of the graph baseline names leaves the gate,
    // also above 0 at the base. Its item is no named exception, and the check compares no number
    // of the table; a key that enters the table needs the line `Exception approved:
    // information.<key>`, and once the base names it, no line. A key that leaves with no item
    // there still fails, and another baseline has no such table.
    let dir = repo_229("information");
    let moved = GRAPH_229
        .replace("graph_a = 5\n", "")
        .replace("governance_exceptions = 3", "governance_exceptions = 2")
        .replace("graph_a = { reason = \"a\", issue = 187 }\n", "")
        + "\n[information]\ngraph_a = { reason = \"shown only\" }\n";
    write(&dir, "tests/graph-baseline.toml", &moved);
    fails_with(
        &check_with_body(&dir, ""),
        "information.graph_a of tests/graph-baseline.toml is new: a key leaves the gate only when the user approves it",
    );
    passes(&check_with_body(
        &dir,
        "Exception approved: information.graph_a",
    ));
    commit(&dir, "graph_a is information");
    passes(&check_against(&dir, "HEAD"));
    let gone = moved.replace("graph_a = { reason = \"shown only\" }\n", "");
    write(&dir, "tests/graph-baseline.toml", &gone);
    fails_with(
        &check_against(&dir, "HEAD~1"),
        "`graph_a` of tests/graph-baseline.toml was 5 at the base, and no baseline of the checkout holds it",
    );
    write(&dir, "tests/graph-baseline.toml", &moved);
    let docs = format!("{DOCS}\n[information]\nlong_docs = {{ reason = \"r\" }}\n");
    write(&dir, "tests/docs-baseline.toml", &docs);
    fails_with(
        &check_against(&dir, "HEAD"),
        "tests/docs-baseline.toml has a table [information]: only tests/graph-baseline.toml has one",
    );
}

#[test]
fn a_new_key_or_a_key_at_0_enters_the_table_of_information_only_approved() {
    // ADR 0048, #229: a key that the base does not hold, or holds at 0, also leaves the gate only
    // with the line `Exception approved: information.<key>`. The base of the second case holds
    // `graph_z = 0`.
    let at_0 = GRAPH_229.replace("tea_b = 2\n", "tea_b = 2\ngraph_z = 0\n");
    let cases = [
        (
            "graph_new",
            repo_229("information-new"),
            GRAPH_229.to_string(),
        ),
        (
            "graph_z",
            repo_with(
                "information-at-0",
                &[
                    ("tests/graph-baseline.toml", &at_0),
                    ("tests/governance/exceptions.rs", "// #229\n"),
                ],
            ),
            GRAPH_229.to_string(),
        ),
    ];
    for (key, dir, base) in cases {
        let text = base + &format!("\n[information]\n{key} = {{ reason = \"shown only\" }}\n");
        write(&dir, "tests/graph-baseline.toml", &text);
        fails_with(
            &check_with_body(&dir, ""),
            &format!("information.{key} of tests/graph-baseline.toml is new"),
        );
        let body = format!("Exception approved: information.{key}");
        passes(&check_with_body(&dir, &body));
    }
}

#[test]
fn a_key_of_the_information_of_the_base_returns_to_the_gate() {
    // ADR 0048: a key that leaves the table `[information]` of the base for a number is back in
    // the gate: its number is the start, and the check says so; the item of its number is a new
    // exception, as for any new number.
    let info = GRAPH_229
        .replace("graph_a = 5\n", "")
        .replace("governance_exceptions = 3", "governance_exceptions = 2")
        .replace("graph_a = { reason = \"a\", issue = 187 }\n", "")
        + "\n[information]\ngraph_a = { reason = \"shown only\" }\n";
    let dir = repo_with(
        "information-back",
        &[
            ("tests/graph-baseline.toml", &info),
            ("tests/governance/exceptions.rs", "// #229\n"),
        ],
    );
    write(&dir, "tests/graph-baseline.toml", GRAPH_229);
    let out = check_with_body(&dir, "Exception approved: numbers.graph_a");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains(
            "`graph_a` of tests/graph-baseline.toml returns from [information] to the gate at 5"
        ) && !text.contains("strict at 0"),
        "{text}"
    );
}
