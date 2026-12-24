//! `.githooks/graph-changes.sh --base <rev>` (issue #228, ADR 0040): the text of the comment of a
//! pull request with the changes of the app graph from the base to the checkout. It lists the
//! edges between the top modules of `src/` and the components of `src/core` that
//! `tests/app-graph-top.dot` adds, removes or counts again, and each key of
//! `tests/graph-baseline.toml` whose number changed. When nothing changed, it prints nothing, and
//! the workflow posts no comment.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};
use zendo_test_support::test_folder;

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/graph-changes.sh");

/// The top graph of the base: three edges.
const TOP: &str = "digraph app_top {\n  rankdir=LR;\n  \"agent\" [label=\"agent\"];\n  \"agent\" -> \"core/shared\" [label=\"27\"];\n  \"agent\" -> \"mcp\" [label=\"2\"];\n  \"core/docs\" -> \"core/large\" [label=\"4\"];\n}\n";

/// The graph baseline of the base: two keys and a table of named exceptions.
const BASELINE: &str = "# The graph.\ngraph_cross_edges = 10\ntea_flat_messages = 3\n\n[tea_kept]\n\"x::Msg\" = { reason = \"input\", issue = 187 }\n";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(["-c", "commit.gpgsign=false"])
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

/// A repository of its own whose first commit, the base, has the top graph and the baseline; it
/// starts empty, without what an earlier run left.
fn repo(name: &str) -> PathBuf {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-graph-changes-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    write(&dir, "tests/app-graph-top.dot", TOP);
    write(&dir, "tests/graph-baseline.toml", BASELINE);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "--no-verify", "-m", "base"]);
    dir
}

/// The run of the script for the checkout of `dir` against `base`.
fn run(dir: &Path, base: &str) -> Output {
    Command::new("sh")
        .arg(SCRIPT)
        .args(["--base", base])
        .current_dir(dir)
        .output()
        .unwrap()
}

/// The text of the comment for the checkout of `dir` against its first commit.
fn comment(dir: &Path) -> String {
    let base = git(dir, &["rev-list", "--max-parents=0", "HEAD"]);
    let out = run(dir, &base);
    assert!(
        out.status.success(),
        "the script should end well: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn has(text: &str, part: &str) {
    assert!(
        text.contains(part),
        "the comment should hold {part:?}:\n{text}"
    );
}

#[test]
fn nothing_changed_prints_nothing() {
    let dir = repo("same");
    assert_eq!(comment(&dir), "");
}

#[test]
fn an_added_edge_between_components_shows() {
    let dir = repo("added");
    let top = TOP.replace(
        "}\n",
        "  \"core/docs\" -> \"core/editor\" [label=\"1\"];\n}\n",
    );
    write(&dir, "tests/app-graph-top.dot", &top);
    let text = comment(&dir);
    has(&text, "<!-- graph-changes -->");
    has(&text, "### Added edges");
    has(&text, "`core/docs` → `core/editor` (1)");
    assert!(!text.contains("Removed"), "no edge went:\n{text}");
}

#[test]
fn a_removed_edge_shows() {
    let dir = repo("removed");
    let top = TOP.replace("  \"agent\" -> \"mcp\" [label=\"2\"];\n", "");
    write(&dir, "tests/app-graph-top.dot", &top);
    let text = comment(&dir);
    has(&text, "### Removed edges");
    has(&text, "`agent` → `mcp` (2)");
    assert!(!text.contains("Added"), "no edge came:\n{text}");
}

#[test]
fn an_edge_counted_again_shows_both_counts() {
    let dir = repo("counted");
    let top = TOP.replace("[label=\"27\"]", "[label=\"25\"]");
    write(&dir, "tests/app-graph-top.dot", &top);
    let text = comment(&dir);
    has(&text, "### Edges counted again");
    has(&text, "`agent` → `core/shared`: 27 → 25");
}

#[test]
fn a_changed_key_of_the_baseline_shows() {
    let dir = repo("key");
    let baseline = BASELINE.replace("= 10", "= 8").replace(
        "tea_flat_messages = 3\n",
        "tea_flat_messages = 3\nnew_key = 4\n",
    );
    write(&dir, "tests/graph-baseline.toml", &baseline);
    let text = comment(&dir);
    has(&text, "`graph_cross_edges` | 10 | 8");
    has(&text, "`new_key` | — | 4");
    assert!(
        !text.contains("tea_flat_messages"),
        "a key that kept its number:\n{text}"
    );
    assert!(
        !text.contains("x::Msg"),
        "a named exception is no key:\n{text}"
    );
}

#[test]
fn a_key_that_leaves_shows_with_a_dash() {
    let dir = repo("gone");
    write(
        &dir,
        "tests/graph-baseline.toml",
        &BASELINE.replace("tea_flat_messages = 3\n", ""),
    );
    has(&comment(&dir), "`tea_flat_messages` | 3 | —");
}

#[test]
fn a_base_without_a_baseline_lists_each_key_as_new() {
    let dir = repo("no-baseline");
    git(&dir, &["rm", "-q", "tests/graph-baseline.toml"]);
    git(
        &dir,
        &["commit", "-q", "--no-verify", "--amend", "-m", "base"],
    );
    write(&dir, "tests/graph-baseline.toml", BASELINE);
    let text = comment(&dir);
    has(&text, "`graph_cross_edges` | — | 10");
    has(&text, "`tea_flat_messages` | — | 3");
}

#[test]
fn a_base_without_a_top_graph_lists_each_edge_as_added() {
    let dir = repo("no-top");
    git(&dir, &["rm", "-q", "tests/app-graph-top.dot"]);
    git(
        &dir,
        &["commit", "-q", "--no-verify", "--amend", "-m", "base"],
    );
    write(&dir, "tests/app-graph-top.dot", TOP);
    let text = comment(&dir);
    has(&text, "`agent` → `mcp` (2)");
    assert!(!text.contains("### Removed edges"), "no edge went:\n{text}");
}

#[test]
fn a_base_that_is_no_commit_fails() {
    let dir = repo("bad-base");
    let out = run(&dir, "no-such-rev");
    assert!(
        !out.status.success(),
        "a base that is no commit should fail"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("no-such-rev"),
        "the failure should name the base: {err}"
    );
}

#[test]
fn an_edge_line_of_another_form_fails() {
    let dir = repo("other-form");
    let top = TOP.replace("[label=\"2\"]", "[label=\"2\", color=red]");
    write(&dir, "tests/app-graph-top.dot", &top);
    let base = git(&dir, &["rev-list", "--max-parents=0", "HEAD"]);
    let out = run(&dir, &base);
    assert!(
        !out.status.success(),
        "an edge that the script cannot read should fail"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("color=red"),
        "the failure should show the line: {err}"
    );
}

/// The script reads each edge of the top graph that the app graph test writes
/// (`report_top::dot_top`), so a new form of its lines fails here and not in the comment.
#[test]
fn each_edge_of_the_committed_top_graph_is_read() {
    let dir = repo("real");
    let real = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/app-graph-top.dot"
    ))
    .unwrap();
    write(&dir, "tests/app-graph-top.dot", "digraph app_top {\n}\n");
    commit_all(&dir, "empty");
    write(&dir, "tests/app-graph-top.dot", &real);
    let base = git(&dir, &["rev-parse", "HEAD"]);
    let out = run(&dir, &base);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    let added = text.lines().filter(|l| l.starts_with("- `")).count();
    let edges = real.lines().filter(|l| l.contains("->")).count();
    assert!(edges > 0, "the committed top graph should have edges");
    assert_eq!(added, edges, "each edge should show as added:\n{text}");
}

fn commit_all(dir: &Path, message: &str) {
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--no-verify", "-m", message]);
}

#[test]
fn an_edge_line_without_spaces_fails() {
    let dir = repo("no-spaces");
    let top = TOP.replace("}\n", "  \"a\"->\"c\" [label=\"1\"];\n}\n");
    write(&dir, "tests/app-graph-top.dot", &top);
    let base = git(&dir, &["rev-list", "--max-parents=0", "HEAD"]);
    let out = run(&dir, &base);
    assert!(
        !out.status.success(),
        "an edge that the script cannot read should fail"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("\"a\"->\"c\""),
        "the failure should show the line: {err}"
    );
}

#[test]
fn a_key_line_of_another_form_fails() {
    let dir = repo("key-form");
    write(
        &dir,
        "tests/graph-baseline.toml",
        &BASELINE.replace("= 10", "= 10 # note"),
    );
    let base = git(&dir, &["rev-list", "--max-parents=0", "HEAD"]);
    let out = run(&dir, &base);
    assert!(
        !out.status.success(),
        "a key that the script cannot read should fail"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("# note"),
        "the failure should show the line: {err}"
    );
}

/// The script reads each key of the committed graph baseline before its tables.
#[test]
fn each_key_of_the_committed_baseline_is_read() {
    let dir = repo("real-keys");
    let real = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/graph-baseline.toml"
    ))
    .unwrap();
    write(&dir, "tests/graph-baseline.toml", "");
    commit_all(&dir, "empty");
    write(&dir, "tests/graph-baseline.toml", &real);
    let base = git(&dir, &["rev-parse", "HEAD"]);
    let out = run(&dir, &base);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    let shown = text.lines().filter(|l| l.contains("| — |")).count();
    let keys = real
        .lines()
        .take_while(|l| !l.starts_with('['))
        .filter(|l| !l.starts_with('#') && l.contains(" = "))
        .count();
    assert!(keys > 0, "the committed baseline should have keys");
    assert_eq!(shown, keys, "each key should show as new:\n{text}");
}

#[test]
fn a_checkout_without_the_top_graph_fails() {
    let dir = repo("no-head-top");
    fs::remove_file(dir.join("tests/app-graph-top.dot")).unwrap();
    let base = git(&dir, &["rev-list", "--max-parents=0", "HEAD"]);
    let out = run(&dir, &base);
    assert!(
        !out.status.success(),
        "a checkout without the file should fail"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("tests/app-graph-top.dot"),
        "the failure should name the file: {err}"
    );
}

#[test]
fn an_empty_count_or_name_fails() {
    for (name, rel, from, to) in [
        (
            "empty-label",
            "tests/app-graph-top.dot",
            "[label=\"2\"]",
            "[label=\"\"]",
        ),
        (
            "empty-node",
            "tests/app-graph-top.dot",
            "\"agent\" -> \"mcp\"",
            "\"\" -> \"mcp\"",
        ),
        ("empty-number", "tests/graph-baseline.toml", "= 10", "= "),
        (
            "empty-name",
            "tests/graph-baseline.toml",
            "graph_cross_edges = 10",
            " = 10",
        ),
    ] {
        let dir = repo(name);
        let text = if rel.ends_with(".dot") { TOP } else { BASELINE };
        write(&dir, rel, &text.replace(from, to));
        let base = git(&dir, &["rev-list", "--max-parents=0", "HEAD"]);
        let out = run(&dir, &base);
        assert!(
            !out.status.success(),
            "{name}: a line with an empty part should fail"
        );
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("of another form"),
            "{name}: the failure should say why: {err}"
        );
    }
}
