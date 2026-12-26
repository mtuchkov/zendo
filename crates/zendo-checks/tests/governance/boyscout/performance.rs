//! AGENTS.md, Boyscout review, part III: `.githooks/boyscout.sh` checks that the evidence holds
//! the table of `.githooks/perf-compare.sh` with no step over its gate, or names the top pull
//! request of the stack whose file holds it.

use super::{
    PERFORMANCE, PR, REFERENCES, REFERENCES_BEFORE_THE_PLATFORM, altered, check, check_against,
    compared, evidence, fails_with, git, measured, references, repo, repo_with, repo_with_main_at,
    write,
};
use std::fs;
use std::path::Path;

#[test]
fn evidence_without_its_performance_part_fails() {
    let dir = repo("no-performance");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "[performance]", "[elsewhere]");
    fails_with(
        &check(&dir),
        "part III: .boyscout/pr-7.boyscout has no [performance]",
    );
}

#[test]
fn a_step_over_its_gate_fails() {
    let dir = repo("over-gate");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "+14.4 % | within |", "+54.4 % | OVER its gate |");
    fails_with(&check(&dir), "part III: a step is over its gate");
}

#[test]
fn a_performance_part_with_no_step_or_no_run_fails() {
    let dir = repo("no-step");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let path = dir.join(format!(".boyscout/pr-{PR}.boyscout"));
    let text = fs::read_to_string(zendo_checks::at(&path)).unwrap();
    let rows: String = text
        .lines()
        .filter(|line| !line.starts_with("| perf-"))
        .map(|line| format!("{line}\n"))
        .collect();
    fs::write(&path, rows).unwrap();
    git(&dir, &["commit", "-q", "-a", "-m", "no step"]);
    fails_with(
        &check(&dir),
        "part III: the table of [performance] has no step",
    );
    altered(&dir, &compared(&dir), "compared = \"\"");
    fails_with(
        &check(&dir),
        "part III: the field compared of [performance] is empty",
    );
}

/// The branch `top` with the evidence of the top pull request 9 of the stack: part III with
/// `table`; the branch `work` stays checked out.
fn top_of_the_stack(dir: &Path, table: &str) {
    stack_top(dir, table, |_| {}, |_| {});
}

/// The branch `top` of `top_of_the_stack`, with the commit of `before` before the run and the
/// commit of `after` after it.
fn stack_top(dir: &Path, table: &str, before: impl Fn(&Path), after: impl Fn(&Path)) {
    git(dir, &["switch", "-q", "-c", "top"]);
    before(dir);
    git(dir, &["add", "-A"]);
    git(
        dir,
        &[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "the top before its run",
        ],
    );
    let table = measured(dir, table);
    after(dir);
    git(dir, &["add", "-A"]);
    git(
        dir,
        &[
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "the top after its run",
        ],
    );
    write(dir, ".boyscout/pr-9.boyscout", &format!("pr = 9\n{table}"));
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "evidence of the top"]);
    git(dir, &["switch", "-q", "work"]);
}

#[test]
fn a_pull_request_of_a_stack_names_the_top_of_its_stack() {
    let dir = repo("stack");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    altered(&dir, "+14.4 % | within |", "+54.4 % | OVER its gate |");
    fails_with(
        &check(&dir),
        "part III: no branch that contains the head of this pull request holds .boyscout/pr-9.boyscout",
    );
    top_of_the_stack(&dir, PERFORMANCE);
    let out = check(&dir);
    assert!(
        out.status.success(),
        "the table of the top pull request counts: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    altered(&dir, "top = 9", "top = \"the last one\"");
    fails_with(
        &check(&dir),
        "part III: the field top of [performance] is not the number of another pull request",
    );
    altered(&dir, "top = \"the last one\"", "top = 7");
    fails_with(
        &check(&dir),
        "part III: the field top of [performance] is not the number of another pull request",
    );
}

#[test]
fn the_top_of_a_stack_with_a_step_over_its_gate_fails() {
    let dir = repo("stack-over");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    top_of_the_stack(
        &dir,
        &PERFORMANCE.replace("+14.4 % | within |", "+54.4 % | OVER its gate |"),
    );
    fails_with(&check(&dir), "\n  top: a step is over its gate");
}

#[test]
fn a_number_of_the_head_over_its_gate_fails_whatever_its_verdict() {
    let dir = repo("number-over");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(
        &dir,
        "| 1.110 ms | +14.4 % | within |",
        "| 1.201 ms | +23.8 % | within |",
    );
    fails_with(&check(&dir), "part III: a step is over its gate");
}

#[test]
fn a_step_with_no_value_fails() {
    let dir = repo("no-value");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(
        &dir,
        "| 1.110 ms | +14.4 % | within |",
        "| - | - | no value |",
    );
    fails_with(&check(&dir), "part III: a step is over its gate");
}

#[test]
fn a_new_step_within_the_gate_of_the_head_passes() {
    let dir = repo_with(
        "new-step",
        REFERENCES,
        &with_step(REFERENCES, "(\"perf-tree\", \"tree_new\", 1),"),
    );
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let new = "| perf-tree | tree_new | 1.000 ms | 1.200 ms | - | 1.110 ms | - | new step |\n";
    altered(
        &dir,
        "lower the reference |\n",
        &format!("lower the reference |\n{new}"),
    );
    let out = check(&dir);
    assert!(
        out.status.success(),
        "a new step does not block: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    altered(
        &dir,
        "| - | 1.110 ms | - | new step |",
        "| - | 1.300 ms | - | new step |",
    );
    fails_with(&check(&dir), "part III: a step is over its gate");
}

#[test]
fn a_removed_step_passes() {
    // perf-compare.sh gives a removed step the reference of main: main lists it, the head not.
    let gone = "| perf-tree | tree_gone | 1.000 ms | 1.200 ms | 0.970 ms | - | - | removed |\n";
    let dir = repo_with(
        "removed-step",
        &with_step(REFERENCES, "(\"perf-tree\", \"tree_gone\", 1),"),
        REFERENCES,
    );
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(
        &dir,
        "lower the reference |\n",
        &format!("lower the reference |\n{gone}"),
    );
    let out = check(&dir);
    assert!(
        out.status.success(),
        "a removed step does not block: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A `main` from before the move of the platform of the runtime (#363) holds its table of
/// references in `src/runtime`: the check reads it there, so a removed step keeps the reference of
/// `main`.
#[test]
fn a_main_before_the_platform_keeps_its_table_of_references() {
    let gone = "| perf-tree | tree_gone | 1.000 ms | 1.200 ms | 0.970 ms | - | - | removed |\n";
    let dir = repo_with_main_at(
        "removed-step-before-the-platform",
        REFERENCES_BEFORE_THE_PLATFORM,
        &with_step(REFERENCES, "(\"perf-tree\", \"tree_gone\", 1),"),
        REFERENCES,
    );
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(
        &dir,
        "lower the reference |\n",
        &format!("lower the reference |\n{gone}"),
    );
    let out = check(&dir);
    assert!(
        out.status.success(),
        "the table of main before the platform counts: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_removed_step_that_the_head_still_has_fails() {
    let dir = repo("removed-listed");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(
        &dir,
        "| 0.970 ms | 1.110 ms | +14.4 % | within |",
        "| 0.970 ms | - | - | removed |",
    );
    fails_with(
        &check(&dir),
        "part III: the table does not match the steps of the head: a removed step that the head lists: perf-tree|tree_open",
    );
}

#[test]
fn a_step_of_the_head_without_a_row_fails() {
    let dir = repo("no-row");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(
        &dir,
        "| perf-tree | tree_expand | 11.000 ms | 13.200 ms | 10.124 ms | 9.900 ms | -2.2 % | within |\n",
        "",
    );
    fails_with(
        &check(&dir),
        "part III: the table does not match the steps of the head: no row for the step perf-tree|tree_expand",
    );
}

#[test]
fn the_top_of_a_stack_whose_run_is_not_in_its_branch_fails() {
    let dir = repo("stack-elsewhere");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    git(&dir, &["switch", "-q", "-c", "elsewhere", "main"]);
    write(&dir, "src/b.rs", "b elsewhere\n");
    git(&dir, &["commit", "-q", "-a", "-m", "elsewhere"]);
    let elsewhere = git(&dir, &["rev-parse", "--short", "HEAD"]);
    git(&dir, &["switch", "-q", "work"]);
    top_of_the_stack(
        &dir,
        &PERFORMANCE.replace("-> HEAD 5b86915d", &format!("-> {elsewhere} {elsewhere}")),
    );
    git(&dir, &["branch", "-q", "-D", "elsewhere"]);
    fails_with(
        &check(&dir),
        &format!("\n  top: the run {elsewhere} is not an ancestor of the head"),
    );
}

#[test]
fn the_top_of_a_stack_without_its_run_fails() {
    let dir = repo("stack-compared");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    top_of_the_stack(
        &dir,
        &PERFORMANCE.replace(
            "compared = \"origin/main 31f37065 -> HEAD 5b86915d\"",
            "compared = \"\"",
        ),
    );
    fails_with(
        &check(&dir),
        "\n  top: the field compared of [performance] is empty",
    );
}

/// The table of references `table` of 3 steps with the step `tuple` added.
fn with_step(table: &str, tuple: &str) -> String {
    assert!(table.contains("; 3] = ["), "a table of 3 steps: {table}");
    table
        .replacen("; 3] = [", "; 4] = [", 1)
        .replacen("];\n", &format!("    {tuple}\n];\n"), 1)
}

#[test]
fn a_run_followed_by_a_change_of_rust_fails() {
    // AGENTS.md, Boyscout review, part III: a change of a Rust file after the run needs a new run.
    let dir = repo("run-late");
    let run = git(&dir, &["rev-parse", "--short", "HEAD"]);
    write(&dir, "src/a.rs", "a, changed after the run\n");
    git(&dir, &["commit", "-q", "-a", "-m", "code after the run"]);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let out = check(&dir);
    assert!(
        out.status.success(),
        "a run followed only by the evidence counts: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let head = git(&dir, &["rev-parse", "--short", &reviewed]);
    let line = compared(&dir);
    altered(
        &dir,
        &line,
        &line.replace(&format!("-> HEAD {head}"), &format!("-> HEAD {run}")),
    );
    fails_with(
        &check(&dir),
        "part III: the pull request changed Rust files after the run",
    );
}

#[test]
fn a_run_that_is_not_an_ancestor_of_the_head_fails() {
    let dir = repo("run-elsewhere");
    git(&dir, &["switch", "-q", "-c", "elsewhere", "main"]);
    write(&dir, "src/b.rs", "b elsewhere\n");
    git(&dir, &["commit", "-q", "-a", "-m", "elsewhere"]);
    let elsewhere = git(&dir, &["rev-parse", "--short", "HEAD"]);
    git(&dir, &["switch", "-q", "work"]);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let head = git(&dir, &["rev-parse", "--short", &reviewed]);
    let line = compared(&dir);
    altered(
        &dir,
        &line,
        &line.replace(&format!("-> HEAD {head}"), &format!("-> HEAD {elsewhere}")),
    );
    fails_with(&check(&dir), "is not an ancestor of the head");
}

#[test]
fn the_top_of_a_stack_with_a_change_of_rust_after_its_run_fails() {
    let dir = repo("stack-late");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    stack_top(
        &dir,
        PERFORMANCE,
        |_| {},
        |dir| write(dir, "src/a.rs", "a of the top, after its run\n"),
    );
    fails_with(
        &check(&dir),
        "\n  top: the pull request changed Rust files after the run",
    );
}

#[test]
fn a_gate_raised_by_hand_fails() {
    let dir = repo("gate-by-hand");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(
        &dir,
        "| 11.000 ms | 13.200 ms | 10.124 ms | 9.900 ms |",
        "| 11.000 ms | 40.000 ms | 10.124 ms | 30.000 ms |",
    );
    fails_with(
        &check(&dir),
        "the gate of perf-tree|tree_expand is not its reference +20 %",
    );
}

#[test]
fn a_stale_reference_fails() {
    let dir = repo("stale-reference");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(
        &dir,
        "| 11.000 ms | 13.200 ms |",
        "| 12.000 ms | 14.400 ms |",
    );
    fails_with(
        &check(&dir),
        "the reference of perf-tree|tree_expand is not 11 ms",
    );
}

#[test]
fn a_row_of_a_step_that_the_head_does_not_list_fails() {
    let dir = repo("unlisted-row");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let other = "| perf-tree | tree_other | 1.000 ms | 1.200 ms | 0.970 ms | 0.990 ms | +2.1 % | within |\n";
    altered(
        &dir,
        "lower the reference |\n",
        &format!("lower the reference |\n{other}"),
    );
    fails_with(
        &check(&dir),
        "a row for a step that the head does not list: perf-tree|tree_other",
    );
    altered(
        &dir,
        "| 0.970 ms | 0.990 ms | +2.1 % | within |",
        "| - | 0.990 ms | - | new step |",
    );
    fails_with(
        &check(&dir),
        "a row for a step that the head does not list: perf-tree|tree_other",
    );
}

#[test]
fn a_step_of_main_keeps_the_reference_of_main_and_a_new_step_takes_the_head() {
    // perf-compare.sh takes the reference of a step from the table of main, and of a new step from
    // the table of the head.
    let of_main = REFERENCES.replace(
        "(\"perf-tree\", \"tree_open\", 1),",
        "(\"perf-tree\", \"tree_open\", 2),",
    );
    let dir = repo_with(
        "main-and-new",
        &of_main,
        &with_step(REFERENCES, "(\"perf-tree\", \"tree_new\", 3),"),
    );
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    fails_with(
        &check(&dir),
        "the reference of perf-tree|tree_open is not 2 ms",
    );
    altered(
        &dir,
        "| tree_open | 1.000 ms | 1.200 ms |",
        "| tree_open | 2.000 ms | 2.400 ms |",
    );
    let new = "| perf-tree | tree_new | 2.000 ms | 2.400 ms | - | 2.100 ms | - | new step |\n";
    altered(
        &dir,
        "lower the reference |\n",
        &format!("lower the reference |\n{new}"),
    );
    fails_with(
        &check(&dir),
        "the reference of perf-tree|tree_new is not 3 ms",
    );
    altered(
        &dir,
        "| tree_new | 2.000 ms | 2.400 ms |",
        "| tree_new | 3.000 ms | 3.600 ms |",
    );
    let out = check(&dir);
    assert!(
        out.status.success(),
        "the references of perf-compare.sh pass: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_main_without_a_table_of_references_takes_the_table_of_the_head() {
    // perf-compare.sh gives a revision without the perf test the test of the checkout, the head.
    let dir = repo_with("main-without-table", "", REFERENCES);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let out = check(&dir);
    assert!(
        out.status.success(),
        "the references of the head count: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn the_top_of_a_stack_that_lacks_a_step_of_its_branch_fails() {
    let dir = repo("stack-no-row");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    top_of_the_stack(&dir, &PERFORMANCE.replace("| perf-tree | tree_expand | 11.000 ms | 13.200 ms | 10.124 ms | 9.900 ms | -2.2 % | within |\n", ""));
    fails_with(
        &check(&dir),
        "\n  top: the table does not match the steps of the head: no row for the step perf-tree|tree_expand",
    );
}

#[test]
fn a_head_without_a_table_of_references_fails() {
    let dir = repo_with("head-without-table", REFERENCES, "");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    fails_with(
        &check(&dir),
        "part III: the head has no table of references",
    );
}

#[test]
fn the_top_of_a_stack_whose_branch_has_no_table_of_references_fails() {
    let dir = repo("stack-without-table");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    stack_top(&dir, PERFORMANCE, |dir| references(dir, ""), |_| {});
    fails_with(&check(&dir), "\n  top: the head has no table of references");
}

#[test]
fn a_table_of_references_that_the_check_cannot_read_fails() {
    // A tuple over two lines: the check reads 2 of the 3 steps that REFERENCE declares.
    let split = REFERENCES.replace(
        "(\"perf-tree\", \"tree_open\", 1),",
        "(\n        \"perf-tree\", \"tree_open\", 1),",
    );
    let dir = repo_with("unread-table", REFERENCES, &split);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let out = check(&dir);
    fails_with(
        &out,
        "part III: the table of references of the head cannot be read: crates/zendo-runtime/src/runtime/terminal_perf_reference_tests.rs of ",
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("declares 3 steps in REFERENCE, and the check reads 2"),
        "{err}"
    );
    assert_eq!(
        err.lines().count(),
        2,
        "one message, and the hint once: {err}"
    );
}

#[test]
fn a_new_step_that_main_lists_fails() {
    // perf-compare.sh calls a step "new step" only when main has no reference for it; a step of
    // main keeps the reference of main, also when the head raises it.
    let raised = REFERENCES.replace(
        "(\"perf-tree\", \"tree_expand\", 11),",
        "(\"perf-tree\", \"tree_expand\", 20),",
    );
    let dir = repo_with("new-step-of-main", REFERENCES, &raised);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(
        &dir,
        "| tree_expand | 11.000 ms | 13.200 ms | 10.124 ms | 9.900 ms | -2.2 % | within |",
        "| tree_expand | 20.000 ms | 24.000 ms | - | 22.000 ms | - | new step |",
    );
    fails_with(
        &check(&dir),
        "the table does not match the steps of the head: a new step that main lists: perf-tree|tree_expand",
    );
}

#[test]
fn a_run_that_names_no_commit_of_main_before_its_arrow_fails() {
    // Skill part III, the run: perf-compare.sh origin/main <head>; the head as "main" would give the
    // references of the head.
    let dir = repo("main-of-the-head");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let main = git(&dir, &["rev-parse", "--short", "main"]);
    let head = git(&dir, &["rev-parse", "--short", &reviewed]);
    let line = compared(&dir);
    altered(
        &dir,
        &line,
        &line.replace(
            &format!("origin/main {main}"),
            &format!("origin/main {head}"),
        ),
    );
    fails_with(
        &check(&dir),
        &format!(
            "part III: the commit {head} before \"->\" in the field compared is not a commit of main"
        ),
    );
}

#[test]
fn the_top_pull_request_of_a_stack_compares_with_main_and_not_with_its_base() {
    // The base of the top pull request is the branch of the pull request below it; main went on
    // after that branch was cut, and the run compares the head with the newer main.
    let dir = repo("stack-base");
    git(&dir, &["branch", "-q", "lower"]);
    git(&dir, &["switch", "-q", "main"]);
    write(&dir, "src/b.rs", "b of main\n");
    git(&dir, &["commit", "-q", "-a", "-m", "main goes on"]);
    git(&dir, &["switch", "-q", "work"]);
    git(&dir, &["merge", "-q", "--no-edit", "main"]);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let out = check_against(&dir, "lower");
    assert!(
        out.status.success(),
        "a run against main counts for the top of a stack: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_lower_pull_request_changed_after_the_top_of_its_stack_was_cut_fails() {
    // Skill part III, when: one run after the last change of code of the stack; the branch of the
    // top does not hold the code that the lower pull request changed after it was cut.
    let dir = repo("stack-behind");
    top_of_the_stack(&dir, PERFORMANCE);
    write(
        &dir,
        "src/a.rs",
        "a of the lower pull request, after the top was cut\n",
    );
    git(
        &dir,
        &["commit", "-q", "-a", "-m", "code after the top was cut"],
    );
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    fails_with(
        &check(&dir),
        "\n  top: does not contain the head of this pull request",
    );
}

#[test]
fn a_branch_that_does_not_contain_the_head_does_not_count_for_the_top() {
    let dir = repo("stack-unrelated");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    git(&dir, &["switch", "-q", "main"]);
    top_of_the_stack(&dir, PERFORMANCE);
    fails_with(
        &check(&dir),
        "\n  top: does not contain the head of this pull request",
    );
}

#[test]
fn a_run_that_names_a_commit_of_the_base_branch_before_its_arrow_fails() {
    // Skill part III, the check: the commit before "->" is a commit of origin/main or of main. The
    // base of the top pull request of a stack is the branch below it, whose commits main does not
    // hold yet.
    let dir = repo("base-not-main");
    git(&dir, &["branch", "-q", "lower"]);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let main = git(&dir, &["rev-parse", "--short", "main"]);
    let lower = git(&dir, &["rev-parse", "--short", "lower"]);
    let line = compared(&dir);
    altered(
        &dir,
        &line,
        &line.replace(
            &format!("origin/main {main}"),
            &format!("origin/main {lower}"),
        ),
    );
    fails_with(
        &check_against(&dir, "lower"),
        &format!(
            "part III: the commit {lower} before \"->\" in the field compared is not a commit of main"
        ),
    );
}
