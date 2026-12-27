//! AGENTS.md, Boyscout review, part III: `.githooks/perf-compare.sh` without a build. `--table`
//! gives the verdict of each step from the lines PERF and PERF-REF of two runs, with the exit
//! codes of the run; `--copy` puts a revision into a folder, with the files of the perf test of
//! the checkout, or of the revision `PERF_TEST_FROM`, when the revision has none.

use super::{git, write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};
use zendo_test_support::test_folder;

fn script() -> PathBuf {
    zendo_checks::at(".githooks/perf-compare.sh")
}

/// A folder of its own for the test `name`, empty.
fn folder(name: &str) -> PathBuf {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-perf-compare-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The line of a step of a run of the perf test: the longest cycle `cycle`, and the reference and
/// the gate of the table of the test, in microseconds.
fn perf(test: &str, step: &str, cycle: u64, reference: u64, gate: u64) -> String {
    format!("PERF\t{test}\t{step}\t{cycle}\t100\t50\t200\t1\t{reference}\t{gate}\n")
}

/// The line of a step of the table of references of the perf test, in microseconds.
fn listed(test: &str, step: &str, reference: u64, gate: u64) -> String {
    format!("PERF-REF\t{test}\t{step}\t{reference}\t{gate}\n")
}

/// The table of the lines `a` of `origin/main` and `b` of `HEAD`, in the folder of the test `name`.
fn table(name: &str, a: &[String], b: &[String]) -> Output {
    let dir = folder(name);
    fs::write(dir.join("a.perf"), a.concat()).unwrap();
    fs::write(dir.join("b.perf"), b.concat()).unwrap();
    Command::new("sh")
        .arg(script())
        .args(["--table", "origin/main", "HEAD", "a.perf", "b.perf"])
        .current_dir(&dir)
        .output()
        .unwrap()
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

/// The table has the row `row`.
fn has_row(out: &Output, row: &str) {
    let text = stdout(out);
    assert!(
        text.lines().any(|line| line == row),
        "the row {row:?} in the table: {text}{}",
        stderr(out)
    );
}

#[test]
fn the_steps_within_their_gates_pass_with_their_verdicts() {
    let a = [
        perf("perf-tree", "tree_open", 1_800, 2_000, 2_400),
        perf("perf-tree", "tree_scan", 2_500, 3_000, 3_600),
        perf("perf-tree", "tree_gone", 900, 1_000, 1_200),
    ];
    let b = [
        listed("perf-tree", "tree_open", 2_000, 2_400),
        listed("perf-tree", "tree_scan", 3_000, 3_600),
        listed("perf-tree", "tree_new", 2_000, 2_400),
        perf("perf-tree", "tree_open", 1_900, 2_000, 2_400),
        perf("perf-tree", "tree_scan", 1_900, 3_000, 3_600),
        perf("perf-tree", "tree_new", 2_100, 2_000, 2_400),
    ];
    let out = table("within", &a, &b);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    has_row(
        &out,
        "| test | step | reference | gate | origin/main | HEAD | change | verdict |",
    );
    has_row(
        &out,
        "| perf-tree | tree_open | 2.000 ms | 2.400 ms | 1.800 ms | 1.900 ms | +5.6 % | within |",
    );
    has_row(
        &out,
        "| perf-tree | tree_scan | 3.000 ms | 3.600 ms | 2.500 ms | 1.900 ms | -24.0 % | lower the reference |",
    );
    has_row(
        &out,
        "| perf-tree | tree_new | 2.000 ms | 2.400 ms | - | 2.100 ms | - | new step |",
    );
    has_row(
        &out,
        "| perf-tree | tree_gone | 1.000 ms | 1.200 ms | 0.900 ms | - | - | removed |",
    );
}

#[test]
fn a_step_over_its_gate_fails_the_run() {
    let a = [
        perf("perf-tree", "tree_open", 900, 1_000, 1_200),
        perf("perf-tree", "tree_scan", 900, 1_000, 1_200),
    ];
    let b = [
        listed("perf-tree", "tree_open", 1_000, 1_200),
        listed("perf-tree", "tree_scan", 1_000, 1_200),
        perf("perf-tree", "tree_open", 1_300, 1_000, 1_200),
        perf("perf-tree", "tree_scan", 1_100, 1_000, 1_200),
    ];
    let out = table("over", &a, &b);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    has_row(
        &out,
        "| perf-tree | tree_open | 1.000 ms | 1.200 ms | 0.900 ms | 1.300 ms | +44.4 % | OVER its gate |",
    );
    has_row(
        &out,
        "| perf-tree | tree_scan | 1.000 ms | 1.200 ms | 0.900 ms | 1.100 ms | +22.2 % | within |",
    );
}

#[test]
fn a_new_step_over_the_gate_of_the_head_fails_the_run() {
    let a = [perf("perf-tree", "tree_open", 900, 1_000, 1_200)];
    let b = [
        listed("perf-tree", "tree_open", 1_000, 1_200),
        listed("perf-tree", "tree_new", 2_000, 2_400),
        perf("perf-tree", "tree_open", 900, 1_000, 1_200),
        perf("perf-tree", "tree_new", 2_500, 2_000, 2_400),
    ];
    let out = table("new-over", &a, &b);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    has_row(
        &out,
        "| perf-tree | tree_new | 2.000 ms | 2.400 ms | - | 2.500 ms | - | OVER its gate |",
    );
}

#[test]
fn a_step_with_no_value_fails_the_run() {
    // A step that the table of the head lists but that gave no number, and a step with no
    // reference in either table.
    let a = [
        perf("perf-tree", "tree_open", 900, 1_000, 1_200),
        perf("perf-tree", "tree_odd", 900, 0, 0),
    ];
    let b = [
        listed("perf-tree", "tree_open", 1_000, 1_200),
        perf("perf-tree", "tree_odd", 900, 0, 0),
    ];
    let out = table("no-value", &a, &b);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    has_row(
        &out,
        "| perf-tree | tree_open | 1.000 ms | 1.200 ms | 0.900 ms | - | - | no value |",
    );
    has_row(
        &out,
        "| perf-tree | tree_odd | - | - | 0.900 ms | 0.900 ms | +0.0 % | no value |",
    );
}

#[test]
fn each_step_keeps_the_best_of_its_runs() {
    let a = [
        perf("perf-tree", "tree_open", 1_100, 1_000, 1_200),
        perf("perf-tree", "tree_open", 900, 1_000, 1_200),
        perf("perf-tree", "tree_open", 1_000, 1_000, 1_200),
    ];
    let b = [
        listed("perf-tree", "tree_open", 1_000, 1_200),
        perf("perf-tree", "tree_open", 1_500, 1_000, 1_200),
        perf("perf-tree", "tree_open", 1_000, 1_000, 1_200),
    ];
    let out = table("best", &a, &b);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    has_row(
        &out,
        "| perf-tree | tree_open | 1.000 ms | 1.200 ms | 0.900 ms | 1.000 ms | +11.1 % | within |",
    );
}

#[test]
fn the_start_goes_apart_with_no_gate() {
    let a = [
        perf("perf-tree", "start", 5_000, 0, 0),
        perf("perf-tree", "tree_open", 900, 1_000, 1_200),
    ];
    let b = [
        listed("perf-tree", "tree_open", 1_000, 1_200),
        perf("perf-tree", "start", 6_000, 0, 0),
        perf("perf-tree", "tree_open", 900, 1_000, 1_200),
    ];
    let out = table("start", &a, &b);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(
        !stdout(&out).contains("| start |"),
        "no row for the start: {}",
        stdout(&out)
    );
    assert!(
        stderr(&out).contains(
            "perf-compare: perf-tree start, no gate: origin/main 5.000 ms, HEAD 6.000 ms"
        ),
        "{}",
        stderr(&out)
    );
}

#[test]
fn a_run_with_no_numbers_or_wrong_arguments_exits_with_2() {
    let refs = [listed("perf-tree", "tree_open", 1_000, 1_200)];
    let numbers = [perf("perf-tree", "tree_open", 900, 1_000, 1_200)];
    let out = table("no-numbers-a", &refs, &numbers);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("origin/main gives no numbers"),
        "{}",
        stderr(&out)
    );
    let out = table("no-numbers-b", &numbers, &refs);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("HEAD gives no numbers"),
        "{}",
        stderr(&out)
    );
    let out = Command::new("sh")
        .arg(script())
        .args(["--table", "origin/main"])
        .current_dir(folder("usage"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("usage:"), "{}", stderr(&out));
}

/// A repository of its own: the commit `old` without the perf test, and the head, checked out,
/// with it. The id of `old`.
fn repo(dir: &Path) -> String {
    git(dir, &["init", "-q", "-b", "main"]);
    write(dir, "src/runtime/terminal.rs", "#[cfg(test)]\nmod tests;\n");
    write(
        dir,
        "src/runtime/terminal_tests.rs",
        "fn waits_so_with(\n    after: u8,\n) -> bool {\n    true\n}\n",
    );
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "old"]);
    let old = git(dir, &["rev-parse", "HEAD"]);
    write(
        dir,
        "src/runtime/terminal_perf_tests.rs",
        "// the perf test\n",
    );
    write(
        dir,
        "src/runtime/terminal_perf_data_tests.rs",
        "// its data\n",
    );
    write(
        dir,
        "src/runtime/terminal.rs",
        "#[cfg(test)]\nmod tests;\n\n#[cfg(test)]\n#[path = \"terminal_perf_tests.rs\"]\nmod perf;\n",
    );
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "the perf test"]);
    old
}

/// `--copy` of the revision `rev` of the repository `dir` into its folder `copy`.
fn copy(dir: &Path, rev: &str) -> Output {
    let out = Command::new("sh")
        .arg(script())
        .args(["--copy", rev, "copy"])
        .current_dir(dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    out
}

fn read(dir: &Path, rel: &str) -> String {
    fs::read_to_string(zendo_checks::at(dir.join(rel))).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

#[test]
fn a_revision_without_the_perf_test_gets_the_test_of_the_checkout() {
    let dir = folder("overlay");
    let old = repo(&dir);
    write(
        &dir,
        "src/runtime/terminal_perf_tests.rs",
        "// the perf test, as the checkout has it\n",
    );
    let out = copy(&dir, &old);
    let copied = dir.join("copy");
    assert!(
        stderr(&out).contains("has no perf test; it gets the test of this checkout"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        read(&copied, "src/runtime/terminal_perf_tests.rs"),
        "// the perf test, as the checkout has it\n"
    );
    assert_eq!(
        read(&copied, "src/runtime/terminal_perf_data_tests.rs"),
        "// its data\n"
    );
    assert_eq!(
        read(&copied, "src/runtime/terminal.rs"),
        "#[cfg(test)]\nmod tests;\n\n#[cfg(test)]\n#[path = \"terminal_perf_tests.rs\"]\nmod perf;\n"
    );
    assert_eq!(
        read(&copied, "src/runtime/terminal_tests.rs"),
        "pub(super) fn waits_so_with(\n    after: u8,\n) -> bool {\n    true\n}\n"
    );
}

#[test]
fn a_revision_with_the_perf_test_keeps_its_own() {
    let dir = folder("own-test");
    repo(&dir);
    write(
        &dir,
        "src/runtime/terminal_perf_tests.rs",
        "// the perf test, changed in the checkout\n",
    );
    let out = copy(&dir, "HEAD");
    let copied = dir.join("copy");
    assert!(
        !stderr(&out).contains("has no perf test"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        read(&copied, "src/runtime/terminal_perf_tests.rs"),
        "// the perf test\n"
    );
    assert_eq!(
        read(&copied, "src/runtime/terminal_tests.rs"),
        "fn waits_so_with(\n    after: u8,\n) -> bool {\n    true\n}\n"
    );
}

/// Part III on a stack whose perf test needs an API that `main` has not: `PERF_TEST_FROM` names
/// the revision whose perf test a revision without one gets, in place of the test of the checkout.
#[test]
fn a_revision_without_the_perf_test_gets_the_test_of_perf_test_from() {
    let dir = folder("test-from");
    let old = repo(&dir);
    write(
        &dir,
        "src/runtime/terminal_perf_tests.rs",
        "// the perf test of the checkout, with a newer API\n",
    );
    let out = Command::new("sh")
        .arg(script())
        .args(["--copy", &old, "copy"])
        .env("PERF_TEST_FROM", "HEAD")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(
        stderr(&out).contains("it gets the test of HEAD"),
        "{}",
        stderr(&out)
    );
    let copied = dir.join("copy");
    assert_eq!(
        read(&copied, "src/runtime/terminal_perf_tests.rs"),
        "// the perf test\n"
    );
    assert_eq!(
        read(&copied, "src/runtime/terminal_perf_data_tests.rs"),
        "// its data\n"
    );
    assert!(
        read(&copied, "src/runtime/terminal.rs").contains("mod perf;"),
        "the copy should declare the perf test"
    );
    assert_eq!(
        read(&copied, "src/runtime/terminal_tests.rs"),
        "pub(super) fn waits_so_with(\n    after: u8,\n) -> bool {\n    true\n}\n"
    );
    let left: Vec<_> = fs::read_dir(zendo_checks::at(&dir))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("copy") && name != "copy")
        .collect();
    assert!(
        left.is_empty(),
        "nothing should stay beside the copy: {left:?}"
    );
}

/// A `PERF_TEST_FROM` without the perf test fails with exit 2 and names it before any copy of the
/// test, and leaves nothing beside the folder, so a run into a new folder fails the same way.
#[test]
fn a_perf_test_from_without_the_test_fails_with_exit_2() {
    let dir = folder("test-from-none");
    let old = repo(&dir);
    let run = |into: &str| {
        Command::new("sh")
            .arg(script())
            .args(["--copy", &old, into])
            .env("PERF_TEST_FROM", &old)
            .current_dir(&dir)
            .output()
            .unwrap()
    };
    for into in ["copy", "copy2"] {
        let out = run(into);
        assert_eq!(out.status.code(), Some(2), "{into}: {}", stderr(&out));
        assert!(
            stderr(&out).contains(&format!("PERF_TEST_FROM {old} has no perf test")),
            "{into}: {}",
            stderr(&out)
        );
    }
    let left: Vec<_> = fs::read_dir(zendo_checks::at(&dir))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("copy") && name != "copy" && name != "copy2")
        .collect();
    assert!(
        left.is_empty(),
        "nothing should stay beside the copies: {left:?}"
    );
}

/// The perf test of the checkout `dir` in the platform of the runtime (ADR 0045, the move of
/// #363): its files beside the files of the commits of `repo`, in `src/runtime/platform`.
fn platform(dir: &Path) {
    write(
        dir,
        "src/runtime/platform/terminal.rs",
        "#[cfg(test)]\nmod tests;\n\n#[cfg(test)]\n#[path = \"terminal_perf_tests.rs\"]\nmod perf;\n",
    );
    write(
        dir,
        "src/runtime/platform/terminal_tests.rs",
        "fn waits_so_with(\n    after: u8,\n) -> bool {\n    true\n}\n",
    );
    write(
        dir,
        "src/runtime/platform/terminal_perf_tests.rs",
        "// the perf test in the platform\n",
    );
    write(
        dir,
        "src/runtime/platform/terminal_perf_data_tests.rs",
        "// its data in the platform\n",
    );
}

/// After the move of the platform (#363) a revision keeps the perf test of its platform, and
/// `main` before the move keeps the one of `src/runtime`.
#[test]
fn a_revision_with_the_perf_test_in_the_platform_keeps_its_own() {
    let dir = folder("platform-own");
    repo(&dir);
    // The move: the files of the terminal leave `src/runtime`.
    git(&dir, &["rm", "-q", "src/runtime/terminal*.rs"]);
    platform(&dir);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "the platform"]);
    let out = copy(&dir, "HEAD");
    let copied = dir.join("copy");
    assert!(
        !stderr(&out).contains("has no perf test"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        read(&copied, "src/runtime/platform/terminal_perf_tests.rs"),
        "// the perf test in the platform\n"
    );
    assert_eq!(
        read(&copied, "src/runtime/platform/terminal_tests.rs"),
        "fn waits_so_with(\n    after: u8,\n) -> bool {\n    true\n}\n"
    );
}

/// A revision from before the move of the platform, without the perf test, gets the test of a
/// checkout whose test lives in the platform, in its own folder `src/runtime`.
#[test]
fn a_revision_before_the_platform_gets_the_test_of_the_platform() {
    let dir = folder("platform-overlay");
    let old = repo(&dir);
    platform(&dir);
    let out = copy(&dir, &old);
    let copied = dir.join("copy");
    assert!(
        stderr(&out).contains("has no perf test; it gets the test of this checkout"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        read(&copied, "src/runtime/terminal_perf_tests.rs"),
        "// the perf test in the platform\n"
    );
    assert_eq!(
        read(&copied, "src/runtime/terminal_perf_data_tests.rs"),
        "// its data in the platform\n"
    );
    assert!(
        read(&copied, "src/runtime/terminal.rs").contains("mod perf;"),
        "the copy should declare the perf test"
    );
    assert!(
        !zendo_checks::at(copied.join("src/runtime/platform")).exists(),
        "the copy keeps the folders of its revision"
    );
}

/// `PERF_TEST_FROM` with its perf test in the platform gives it to a revision from before the
/// move, in the folder `src/runtime` of that revision.
#[test]
fn a_revision_before_the_platform_gets_the_platform_test_of_perf_test_from() {
    let dir = folder("platform-test-from");
    let old = repo(&dir);
    platform(&dir);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "the platform"]);
    let out = Command::new("sh")
        .arg(script())
        .args(["--copy", &old, "copy"])
        .env("PERF_TEST_FROM", "HEAD")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let copied = dir.join("copy");
    assert_eq!(
        read(&copied, "src/runtime/terminal_perf_tests.rs"),
        "// the perf test in the platform\n"
    );
    assert_eq!(
        read(&copied, "src/runtime/terminal_tests.rs"),
        "pub(super) fn waits_so_with(\n    after: u8,\n) -> bool {\n    true\n}\n"
    );
    assert!(
        !zendo_checks::at(copied.join("src/runtime/platform")).exists(),
        "the copy keeps the folders of its revision"
    );
}

/// The perf test of the checkout `dir` in the platform of the crate of the runtime (ADR 0049, step
/// C5): the files of `platform`, in `crates/zendo-runtime/src/runtime/platform`.
fn runtime_crate(dir: &Path) {
    platform(dir);
    let (from, to) = (
        "src/runtime/platform",
        "crates/zendo-runtime/src/runtime/platform",
    );
    for file in [
        "terminal.rs",
        "terminal_tests.rs",
        "terminal_perf_tests.rs",
        "terminal_perf_data_tests.rs",
    ] {
        let text = read(dir, &format!("{from}/{file}"));
        write(dir, &format!("{to}/{file}"), &text);
    }
    git(
        dir,
        &[
            "rm",
            "-q",
            "-r",
            "--cached",
            "--ignore-unmatch",
            "src/runtime",
        ],
    );
    fs::remove_dir_all(dir.join("src/runtime")).unwrap();
}

/// After the move of the runtime to its crate (ADR 0049) a revision keeps the perf test of the
/// platform of its crate.
#[test]
fn a_revision_with_the_perf_test_in_the_crate_of_the_runtime_keeps_its_own() {
    let dir = folder("crate-own");
    repo(&dir);
    runtime_crate(&dir);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "the crate of the runtime"]);
    let out = copy(&dir, "HEAD");
    let copied = dir.join("copy");
    assert!(
        !stderr(&out).contains("has no perf test"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        read(
            &copied,
            "crates/zendo-runtime/src/runtime/platform/terminal_perf_tests.rs"
        ),
        "// the perf test in the platform\n"
    );
}

/// `PERF_TEST_FROM` with its perf test in the crate of the runtime gives it to a revision from
/// before the crate, in the folder of that revision, and leaves no folder of the crate in the copy.
#[test]
fn a_revision_before_the_crate_gets_the_crate_test_of_perf_test_from() {
    let dir = folder("crate-test-from");
    let old = repo(&dir);
    runtime_crate(&dir);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "the crate of the runtime"]);
    let out = Command::new("sh")
        .arg(script())
        .args(["--copy", &old, "copy"])
        .env("PERF_TEST_FROM", "HEAD")
        .current_dir(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let copied = dir.join("copy");
    assert_eq!(
        read(&copied, "src/runtime/terminal_perf_tests.rs"),
        "// the perf test in the platform\n"
    );
    assert!(
        !zendo_checks::at(copied.join("crates")).exists(),
        "the copy keeps the folders of its revision"
    );
}

/// The perf test of the checkout `dir` beside the binding at the root of the runtime (plan of the
/// platform crate, commit 13): the files of `runtime_crate`, in `crates/zendo-runtime/src/runtime`,
/// and the loop of the platform in `event_loop.rs`.
fn runtime_root(dir: &Path) {
    runtime_crate(dir);
    let (from, to) = (
        "crates/zendo-runtime/src/runtime/platform",
        "crates/zendo-runtime/src/runtime",
    );
    for file in [
        "terminal.rs",
        "terminal_tests.rs",
        "terminal_perf_tests.rs",
        "terminal_perf_data_tests.rs",
    ] {
        let text = read(dir, &format!("{from}/{file}"));
        write(dir, &format!("{to}/{file}"), &text);
        fs::remove_file(dir.join(format!("{from}/{file}"))).unwrap();
    }
    write(dir, &format!("{from}/event_loop.rs"), "// the loop\n");
}

/// After the move of the binding to the root of the runtime a revision keeps the perf test of
/// that root.
#[test]
fn a_revision_with_the_perf_test_at_the_root_of_the_runtime_keeps_its_own() {
    let dir = folder("root-own");
    repo(&dir);
    runtime_root(&dir);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "the binding at the root"]);
    let out = copy(&dir, "HEAD");
    let copied = dir.join("copy");
    assert!(
        !stderr(&out).contains("has no perf test"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        read(
            &copied,
            "crates/zendo-runtime/src/runtime/terminal_perf_tests.rs"
        ),
        "// the perf test in the platform\n"
    );
}

/// A revision with the perf test in the platform of the crate, without the perf test, gets the
/// test of a checkout whose test lives at the root of the runtime, in the platform of its crate.
#[test]
fn a_revision_with_the_platform_in_the_crate_gets_the_test_of_the_root() {
    let dir = folder("root-overlay");
    repo(&dir);
    runtime_crate(&dir);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "the crate of the runtime"]);
    let platform = "crates/zendo-runtime/src/runtime/platform";
    git(
        &dir,
        &["rm", "-q", &format!("{platform}/terminal_perf*_tests.rs")],
    );
    git(&dir, &["commit", "-q", "-m", "no perf test"]);
    let old = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["checkout", "-q", "HEAD~1"]);
    runtime_root(&dir);
    let out = copy(&dir, &old);
    let copied = dir.join("copy");
    assert!(
        stderr(&out).contains("has no perf test; it gets the test of this checkout"),
        "{}",
        stderr(&out)
    );
    assert_eq!(
        read(&copied, &format!("{platform}/terminal_perf_tests.rs")),
        "// the perf test in the platform\n"
    );
    assert!(
        read(&copied, &format!("{platform}/terminal.rs")).contains("mod perf;"),
        "the copy should declare the perf test"
    );
}
