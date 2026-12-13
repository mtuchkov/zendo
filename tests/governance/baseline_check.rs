//! `.githooks/baseline-check.sh --base <rev>` (issue #223): a number of `tests/graph-baseline.toml`
//! or `tests/core-baseline.toml` shall not go above its value at the base, and the baseline shall
//! not get a named exception that the base does not have. CI runs it against the merge base of a
//! pull request, or against the commit before a push. A key that the tests of the base do not
//! name is new: its number and its names are the start. A key that the tests of the base name and
//! the baseline of the base does not hold was strict at 0.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/baseline-check.sh");

/// The graph baseline of the base: two keys and a table of named exceptions.
const GRAPH: &str = "# The graph.\ngraph_a = 5\ntea_b = 2\n\n[tea_b_kept]\n\"x::Msg::Key\" = { reason = \"input\", issue = 187 }\n";

/// The core baseline of the base.
const CORE: &str = "# The core.\nold_pattern = 3\n";

/// The tests of the base: they name each key, `gone` too, which the baseline of the base does not
/// hold: it is strict at 0.
const TESTS: &str = "fn t() { check(\"graph_a\"); check(\"tea_b\"); check(\"tea_b_kept\"); check(\"old_pattern\"); check(\"gone\"); }\n";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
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
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A repository of its own whose first commit, the base, has both baselines and the tests that
/// name their keys; it starts empty, without what an earlier run left.
fn repo(name: &str) -> PathBuf {
    let dir = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!(
        "zendo-baseline-check-{name}-{}",
        zendo::runtime::test_folder::tag()
    )));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    write(&dir, "tests/graph-baseline.toml", GRAPH);
    write(&dir, "tests/core-baseline.toml", CORE);
    write(&dir, "tests/governance/check.rs", TESTS);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "--no-verify", "-m", "base"]);
    dir
}

/// The check of the checkout of `dir` against its first commit.
fn check(dir: &Path) -> Output {
    let base = git(dir, &["rev-list", "--max-parents=0", "HEAD"]);
    Command::new("sh")
        .arg(SCRIPT)
        .args(["--base", &base])
        .current_dir(dir)
        .output()
        .unwrap()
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
fn a_number_below_the_base_and_a_key_that_leaves_pass() {
    let dir = repo("below");
    write(
        &dir,
        "tests/graph-baseline.toml",
        &GRAPH
            .replace("graph_a = 5\n", "")
            .replace("tea_b = 2", "tea_b = 1"),
    );
    passes(&check(&dir));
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
