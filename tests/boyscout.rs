//! AGENTS.md, Boyscout review: `.githooks/boyscout.sh` checks that a pull request commits
//! `.boyscout/pr-<number>.boyscout`, in which an architect (part I, TEA) and a reviewer (part II,
//! requirements) reviewed the change and a critic agreed with each part, with no code of the pull
//! request after the review and no file that `main` holds; part III holds the table of
//! `.githooks/perf-compare.sh` with no step over its gate, or names the top pull request of the
//! stack whose file holds it.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/boyscout.sh");
const PR: &str = "7";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(dir).args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn write(dir: &Path, rel: &str, text: &str) {
    let path = dir.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A repository of its own: `main` with code and the evidence of an earlier pull request, and the
/// branch `work` with a change of code.
fn repo(name: &str) -> PathBuf {
    repo_with(name, REFERENCES, REFERENCES)
}

/// The repository of `repo`, with the table of references `of_main` on `main` and `of_work` on
/// `work` (no file for "").
fn repo_with(name: &str, of_main: &str, of_work: &str) -> PathBuf {
    let dir = zendo::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-boyscout-{name}-{}", zendo::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    write(&dir, "src/a.rs", "a\n");
    write(&dir, "src/b.rs", "b\n");
    write(&dir, ".boyscout/.gitkeep", "");
    write(&dir, ".boyscout/pr-1.boyscout", "pr = 1\n");
    references(&dir, of_main);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "base"]);
    git(&dir, &["switch", "-q", "-c", "work"]);
    write(&dir, "src/a.rs", "a of the pull request\n");
    references(&dir, of_work);
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "code"]);
    dir
}

/// The table of references `text` in the work tree of `dir`, or no file for "".
fn references(dir: &Path, text: &str) {
    if text.is_empty() {
        let _ = std::fs::remove_file(dir.join(REFERENCES_PATH));
    } else {
        write(dir, REFERENCES_PATH, text);
    }
}

/// The table of references of the perf tests of the repository: the steps that part III shall
/// have a row for.
const REFERENCES_PATH: &str = "src/runtime/terminal_perf_reference_tests.rs";
const REFERENCES: &str = "const REFERENCE: [(&str, &str, u64); 3] = [\n    (\"perf-document-10-mb\", \"open\", 2), // 1,371 us\n    (\"perf-tree\", \"tree_open\", 1),           // 970 us\n    (\"perf-tree\", \"tree_expand\", 11),        // 10,124 us\n];\n";

/// Part III of the evidence: the table of `.githooks/perf-compare.sh`, every step within its gate;
/// `measured` puts in the commits of the run.
const PERFORMANCE: &str = "\n[performance]\ncompared = \"origin/main 31f37065 -> HEAD 5b86915d\"\ntable = \"\"\"\n| test | step | reference | gate | origin/main | HEAD | change | verdict |\n|---|---|---|---|---|---|---|---|\n| perf-tree | tree_open | 1.000 ms | 1.200 ms | 0.970 ms | 1.110 ms | +14.4 % | within |\n| perf-tree | tree_expand | 11.000 ms | 13.200 ms | 10.124 ms | 9.900 ms | -2.2 % | within |\n| perf-document-10-mb | open | 2.000 ms | 2.400 ms | 1.371 ms | 0.980 ms | -28.5 % | lower the reference |\n\"\"\"\n";

/// The part III `table` with the commits of a run of `.githooks/perf-compare.sh origin/main HEAD`
/// at the head of `dir`: `main` and the head.
fn measured(dir: &Path, table: &str) -> String {
    let main = git(dir, &["rev-parse", "--short", "main"]);
    let head = git(dir, &["rev-parse", "--short", "HEAD"]);
    table.replace("origin/main 31f37065", &format!("origin/main {main}")).replace("-> HEAD 5b86915d", &format!("-> HEAD {head}"))
}

/// The line of the field `compared` of the evidence of the pull request.
fn compared(dir: &Path) -> String {
    let text = std::fs::read_to_string(dir.join(format!(".boyscout/pr-{PR}.boyscout"))).unwrap();
    text.lines().find(|line| line.starts_with("compared = ")).unwrap().to_string()
}

/// The evidence of a review of `reviewed`, with the critic of part II, part III of a run at the
/// head, and `rest` after the parts; the file of `main` goes.
fn evidence(dir: &Path, reviewed: &str, critic: &str, rest: &str) {
    let _ = std::fs::remove_file(dir.join(".boyscout/pr-1.boyscout"));
    let performance = measured(dir, PERFORMANCE);
    let text = format!(
        "pr = {PR}\nreviewed = \"{reviewed}\"\ndate = \"2026-12-11\"\n\n[tea]\narchitect = \"done\"\ncritic = \"agreed\"\n\n[requirements]\nreviewer = \"done\"\ncritic = \"{critic}\"\n{performance}{rest}"
    );
    write(dir, &format!(".boyscout/pr-{PR}.boyscout"), &text);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "evidence"]);
}

fn check(dir: &Path) -> Output {
    check_against(dir, "main")
}

/// The check of the head of `dir` against the base `base`.
fn check_against(dir: &Path, base: &str) -> Output {
    let head = git(dir, &["rev-parse", "HEAD"]);
    Command::new("sh").arg(SCRIPT).args([PR, &head, base]).current_dir(dir).output().unwrap()
}

fn fails_with(out: &Output, text: &str) {
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success() && err.contains(text), "the check should fail with {text:?}: {err}");
}

#[test]
fn a_pull_request_without_its_evidence_fails() {
    let dir = repo("missing");
    fails_with(&check(&dir), "pr-7.boyscout is missing");
}

#[test]
fn the_evidence_of_an_agreed_review_passes() {
    let dir = repo("agreed");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "\n[[finding]]\nid = \"B-1\"\npart = \"tea\"\nseverity = \"low\"\noutcome = \"fixed\"\n");
    let out = check(&dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn a_critic_that_did_not_agree_fails() {
    let dir = repo("critic");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "rejected", "");
    fails_with(&check(&dir), "part II: the field critic");
}

#[test]
fn a_finding_without_a_part_fails() {
    let dir = repo("part");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "\n[[finding]]\nid = \"B-1\"\nseverity = \"low\"\noutcome = \"fixed\"\n");
    fails_with(&check(&dir), "with a part");
}

#[test]
fn a_finding_without_an_outcome_fails() {
    let dir = repo("outcome");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "\n[[finding]]\nid = \"B-1\"\npart = \"tea\"\nseverity = \"low\"\noutcome = \"fixed\"\n\n[[finding]]\nid = \"B-2\"\npart = \"requirements\"\nseverity = \"low\"\n");
    fails_with(&check(&dir), "2 findings");
}

#[test]
fn code_of_the_pull_request_after_the_review_fails() {
    let dir = repo("late");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    write(&dir, "src/a.rs", "a, changed after the review\n");
    git(&dir, &["commit", "-q", "-a", "-m", "late"]);
    fails_with(&check(&dir), "after the review");
}

#[test]
fn a_change_of_docs_after_the_review_fails() {
    let dir = repo("docs");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    write(&dir, "docs/zendo/a.md", "a requirement, written after the review\n");
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "late docs"]);
    fails_with(&check(&dir), "docs/zendo/a.md");
}

#[test]
fn evidence_written_before_the_reviewed_commit_fails() {
    // The review saw a commit of a side branch; the evidence was written on `work` before that
    // branch came in, so it is earlier than the reviewed code.
    let dir = repo("early");
    git(&dir, &["switch", "-q", "-c", "side"]);
    write(&dir, "src/a.rs", "a of the side branch\n");
    git(&dir, &["commit", "-q", "-a", "-m", "side code"]);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["switch", "-q", "work"]);
    evidence(&dir, &reviewed, "agreed", "");
    git(&dir, &["merge", "-q", "--no-edit", "side"]);
    fails_with(&check(&dir), "was written before the reviewed commit");
}

#[test]
fn a_file_that_a_merge_of_main_brings_unchanged_does_not_count() {
    let dir = repo("merged");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    git(&dir, &["switch", "-q", "main"]);
    write(&dir, "src/b.rs", "b of main\n");
    git(&dir, &["commit", "-q", "-a", "-m", "main goes on"]);
    git(&dir, &["switch", "-q", "work"]);
    git(&dir, &["merge", "-q", "--no-edit", "main"]);
    let out = check(&dir);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn a_boyscout_file_that_main_holds_shall_go() {
    let dir = repo("stale");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    write(&dir, ".boyscout/pr-1.boyscout", "pr = 1\n");
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "keep the old file"]);
    fails_with(&check(&dir), "pr-1.boyscout");
}

/// The evidence of `evidence` with `from` replaced by `to`, committed.
fn altered(dir: &Path, from: &str, to: &str) {
    let path = dir.join(format!(".boyscout/pr-{PR}.boyscout"));
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains(from), "{from:?} in {text}");
    std::fs::write(&path, text.replacen(from, to, 1)).unwrap();
    git(dir, &["commit", "-q", "-a", "-m", "altered evidence"]);
}

#[test]
fn evidence_of_another_pull_request_fails() {
    let dir = repo("other-pr");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "pr = 7", "pr = 8");
    fails_with(&check(&dir), "the field pr");
}

#[test]
fn a_part_one_without_its_architect_or_critic_fails() {
    let dir = repo("tea");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "architect = \"done\"", "architect = \"waits\"");
    fails_with(&check(&dir), "part I: the field architect");
    altered(&dir, "architect = \"waits\"", "architect = \"done\"");
    altered(&dir, "critic = \"agreed\"", "critic = \"rejected\"");
    fails_with(&check(&dir), "part I: the field critic");
}

#[test]
fn a_reviewed_commit_that_is_empty_unknown_or_not_an_ancestor_fails() {
    let dir = repo("reviewed");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, &reviewed, "");
    fails_with(&check(&dir), "names no reviewed commit");
    altered(&dir, "reviewed = \"\"", "reviewed = \"0123456789abcdef0123456789abcdef01234567\"");
    fails_with(&check(&dir), "is not in the history");
    git(&dir, &["switch", "-q", "-c", "elsewhere", "main"]);
    write(&dir, "src/b.rs", "b elsewhere\n");
    git(&dir, &["commit", "-q", "-a", "-m", "elsewhere"]);
    let elsewhere = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["switch", "-q", "work"]);
    altered(&dir, "0123456789abcdef0123456789abcdef01234567", &elsewhere);
    fails_with(&check(&dir), "is not an ancestor of the head");
}

#[test]
fn a_finding_without_a_severity_fails() {
    let dir = repo("severity");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "\n[[finding]]\nid = \"B-1\"\npart = \"tea\"\noutcome = \"fixed\"\n");
    fails_with(&check(&dir), "with a severity");
}

#[test]
fn a_part_two_without_its_reviewer_fails() {
    let dir = repo("reviewer");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "reviewer = \"done\"", "reviewer = \"waits\"");
    fails_with(&check(&dir), "part II: the field reviewer");
}

#[test]
fn a_merge_of_main_that_changes_a_file_of_the_pull_request_fails() {
    // Main and the pull request change the same file; the merge after the review gives it a text
    // that the review did not see.
    let dir = repo("merge-change");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    git(&dir, &["switch", "-q", "main"]);
    write(&dir, "src/a.rs", "a of main\n");
    git(&dir, &["commit", "-q", "-a", "-m", "main changes a"]);
    git(&dir, &["switch", "-q", "work"]);
    let merged = Command::new("git").arg("-C").arg(&dir).args(["-c", "user.name=t", "-c", "user.email=t@t", "merge", "-q", "--no-edit", "main"]).output().unwrap();
    assert!(!merged.status.success(), "the merge has a conflict");
    write(&dir, "src/a.rs", "a of the pull request and of main\n");
    git(&dir, &["commit", "-q", "-a", "-m", "merge main"]);
    fails_with(&check(&dir), "after the review");
}

#[test]
fn evidence_without_its_performance_part_fails() {
    let dir = repo("no-performance");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "[performance]", "[elsewhere]");
    fails_with(&check(&dir), "part III: .boyscout/pr-7.boyscout has no [performance]");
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
    let text = std::fs::read_to_string(&path).unwrap();
    let rows: String = text.lines().filter(|line| !line.starts_with("| perf-")).map(|line| format!("{line}\n")).collect();
    std::fs::write(&path, rows).unwrap();
    git(&dir, &["commit", "-q", "-a", "-m", "no step"]);
    fails_with(&check(&dir), "part III: the table of [performance] has no step");
    altered(&dir, &compared(&dir), "compared = \"\"");
    fails_with(&check(&dir), "part III: the field compared of [performance] is empty");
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
    git(dir, &["commit", "-q", "--allow-empty", "-m", "the top before its run"]);
    let table = measured(dir, table);
    after(dir);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "the top after its run"]);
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
    fails_with(&check(&dir), "part III: no branch that contains the head of this pull request holds .boyscout/pr-9.boyscout");
    top_of_the_stack(&dir, PERFORMANCE);
    let out = check(&dir);
    assert!(out.status.success(), "the table of the top pull request counts: {}", String::from_utf8_lossy(&out.stderr));
    altered(&dir, "top = 9", "top = \"the last one\"");
    fails_with(&check(&dir), "part III: the field top of [performance] is not the number of another pull request");
    altered(&dir, "top = \"the last one\"", "top = 7");
    fails_with(&check(&dir), "part III: the field top of [performance] is not the number of another pull request");
}

#[test]
fn the_top_of_a_stack_with_a_step_over_its_gate_fails() {
    let dir = repo("stack-over");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    top_of_the_stack(&dir, &PERFORMANCE.replace("+14.4 % | within |", "+54.4 % | OVER its gate |"));
    fails_with(&check(&dir), "\n  top: a step is over its gate");
}

#[test]
fn a_number_of_the_head_over_its_gate_fails_whatever_its_verdict() {
    let dir = repo("number-over");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "| 1.110 ms | +14.4 % | within |", "| 1.201 ms | +23.8 % | within |");
    fails_with(&check(&dir), "part III: a step is over its gate");
}

#[test]
fn a_step_with_no_value_fails() {
    let dir = repo("no-value");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "| 1.110 ms | +14.4 % | within |", "| - | - | no value |");
    fails_with(&check(&dir), "part III: a step is over its gate");
}

#[test]
fn a_new_step_within_the_gate_of_the_head_passes() {
    let dir = repo_with("new-step", REFERENCES, &with_step(REFERENCES, "(\"perf-tree\", \"tree_new\", 1),"));
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let new = "| perf-tree | tree_new | 1.000 ms | 1.200 ms | - | 1.110 ms | - | new step |\n";
    altered(&dir, "lower the reference |\n", &format!("lower the reference |\n{new}"));
    let out = check(&dir);
    assert!(out.status.success(), "a new step does not block: {}", String::from_utf8_lossy(&out.stderr));
    altered(&dir, "| - | 1.110 ms | - | new step |", "| - | 1.300 ms | - | new step |");
    fails_with(&check(&dir), "part III: a step is over its gate");
}

#[test]
fn a_removed_step_passes() {
    // perf-compare.sh gives a removed step the reference of main: main lists it, the head not.
    let gone = "| perf-tree | tree_gone | 1.000 ms | 1.200 ms | 0.970 ms | - | - | removed |\n";
    let dir = repo_with("removed-step", &with_step(REFERENCES, "(\"perf-tree\", \"tree_gone\", 1),"), REFERENCES);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "lower the reference |\n", &format!("lower the reference |\n{gone}"));
    let out = check(&dir);
    assert!(out.status.success(), "a removed step does not block: {}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn a_removed_step_that_the_head_still_has_fails() {
    let dir = repo("removed-listed");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "| 0.970 ms | 1.110 ms | +14.4 % | within |", "| 0.970 ms | - | - | removed |");
    fails_with(&check(&dir), "part III: the table does not match the steps of the head: a removed step that the head lists: perf-tree|tree_open");
}

#[test]
fn a_step_of_the_head_without_a_row_fails() {
    let dir = repo("no-row");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "| perf-tree | tree_expand | 11.000 ms | 13.200 ms | 10.124 ms | 9.900 ms | -2.2 % | within |\n", "");
    fails_with(&check(&dir), "part III: the table does not match the steps of the head: no row for the step perf-tree|tree_expand");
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
    top_of_the_stack(&dir, &PERFORMANCE.replace("-> HEAD 5b86915d", &format!("-> {elsewhere} {elsewhere}")));
    git(&dir, &["branch", "-q", "-D", "elsewhere"]);
    fails_with(&check(&dir), &format!("\n  top: the run {elsewhere} is not an ancestor of the head"));
}

#[test]
fn the_top_of_a_stack_without_its_run_fails() {
    let dir = repo("stack-compared");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    top_of_the_stack(&dir, &PERFORMANCE.replace("compared = \"origin/main 31f37065 -> HEAD 5b86915d\"", "compared = \"\""));
    fails_with(&check(&dir), "\n  top: the field compared of [performance] is empty");
}

/// The table of references `table` of 3 steps with the step `tuple` added.
fn with_step(table: &str, tuple: &str) -> String {
    assert!(table.contains("; 3] = ["), "a table of 3 steps: {table}");
    table.replacen("; 3] = [", "; 4] = [", 1).replacen("];\n", &format!("    {tuple}\n];\n"), 1)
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
    assert!(out.status.success(), "a run followed only by the evidence counts: {}", String::from_utf8_lossy(&out.stderr));
    let head = git(&dir, &["rev-parse", "--short", &reviewed]);
    let line = compared(&dir);
    altered(&dir, &line, &line.replace(&format!("-> HEAD {head}"), &format!("-> HEAD {run}")));
    fails_with(&check(&dir), "part III: the pull request changed Rust files after the run");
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
    altered(&dir, &line, &line.replace(&format!("-> HEAD {head}"), &format!("-> HEAD {elsewhere}")));
    fails_with(&check(&dir), "is not an ancestor of the head");
}

#[test]
fn the_top_of_a_stack_with_a_change_of_rust_after_its_run_fails() {
    let dir = repo("stack-late");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    stack_top(&dir, PERFORMANCE, |_| {}, |dir| write(dir, "src/a.rs", "a of the top, after its run\n"));
    fails_with(&check(&dir), "\n  top: the pull request changed Rust files after the run");
}

#[test]
fn a_gate_raised_by_hand_fails() {
    let dir = repo("gate-by-hand");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "| 11.000 ms | 13.200 ms | 10.124 ms | 9.900 ms |", "| 11.000 ms | 40.000 ms | 10.124 ms | 30.000 ms |");
    fails_with(&check(&dir), "the gate of perf-tree|tree_expand is not its reference +20 %");
}

#[test]
fn a_stale_reference_fails() {
    let dir = repo("stale-reference");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "| 11.000 ms | 13.200 ms |", "| 12.000 ms | 14.400 ms |");
    fails_with(&check(&dir), "the reference of perf-tree|tree_expand is not 11 ms");
}

#[test]
fn a_row_of_a_step_that_the_head_does_not_list_fails() {
    let dir = repo("unlisted-row");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let other = "| perf-tree | tree_other | 1.000 ms | 1.200 ms | 0.970 ms | 0.990 ms | +2.1 % | within |\n";
    altered(&dir, "lower the reference |\n", &format!("lower the reference |\n{other}"));
    fails_with(&check(&dir), "a row for a step that the head does not list: perf-tree|tree_other");
    altered(&dir, "| 0.970 ms | 0.990 ms | +2.1 % | within |", "| - | 0.990 ms | - | new step |");
    fails_with(&check(&dir), "a row for a step that the head does not list: perf-tree|tree_other");
}

#[test]
fn a_step_of_main_keeps_the_reference_of_main_and_a_new_step_takes_the_head() {
    // perf-compare.sh takes the reference of a step from the table of main, and of a new step from
    // the table of the head.
    let of_main = REFERENCES.replace("(\"perf-tree\", \"tree_open\", 1),", "(\"perf-tree\", \"tree_open\", 2),");
    let dir = repo_with("main-and-new", &of_main, &with_step(REFERENCES, "(\"perf-tree\", \"tree_new\", 3),"));
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    fails_with(&check(&dir), "the reference of perf-tree|tree_open is not 2 ms");
    altered(&dir, "| tree_open | 1.000 ms | 1.200 ms |", "| tree_open | 2.000 ms | 2.400 ms |");
    let new = "| perf-tree | tree_new | 2.000 ms | 2.400 ms | - | 2.100 ms | - | new step |\n";
    altered(&dir, "lower the reference |\n", &format!("lower the reference |\n{new}"));
    fails_with(&check(&dir), "the reference of perf-tree|tree_new is not 3 ms");
    altered(&dir, "| tree_new | 2.000 ms | 2.400 ms |", "| tree_new | 3.000 ms | 3.600 ms |");
    let out = check(&dir);
    assert!(out.status.success(), "the references of perf-compare.sh pass: {}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn a_main_without_a_table_of_references_takes_the_table_of_the_head() {
    // perf-compare.sh gives a revision without the perf test the test of the checkout, the head.
    let dir = repo_with("main-without-table", "", REFERENCES);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let out = check(&dir);
    assert!(out.status.success(), "the references of the head count: {}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn the_top_of_a_stack_that_lacks_a_step_of_its_branch_fails() {
    let dir = repo("stack-no-row");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    top_of_the_stack(&dir, &PERFORMANCE.replace("| perf-tree | tree_expand | 11.000 ms | 13.200 ms | 10.124 ms | 9.900 ms | -2.2 % | within |\n", ""));
    fails_with(&check(&dir), "\n  top: the table does not match the steps of the head: no row for the step perf-tree|tree_expand");
}

#[test]
fn a_head_without_a_table_of_references_fails() {
    let dir = repo_with("head-without-table", REFERENCES, "");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    fails_with(&check(&dir), "part III: the head has no table of references");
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
    let split = REFERENCES.replace("(\"perf-tree\", \"tree_open\", 1),", "(\n        \"perf-tree\", \"tree_open\", 1),");
    let dir = repo_with("unread-table", REFERENCES, &split);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    let out = check(&dir);
    fails_with(&out, "part III: the table of references of the head cannot be read: src/runtime/terminal_perf_reference_tests.rs of ");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("declares 3 steps in REFERENCE, and the check reads 2"), "{err}");
    assert_eq!(err.lines().count(), 2, "one message, and the hint once: {err}");
}

#[test]
fn a_new_step_that_main_lists_fails() {
    // perf-compare.sh calls a step "new step" only when main has no reference for it; a step of
    // main keeps the reference of main, also when the head raises it.
    let raised = REFERENCES.replace("(\"perf-tree\", \"tree_expand\", 11),", "(\"perf-tree\", \"tree_expand\", 20),");
    let dir = repo_with("new-step-of-main", REFERENCES, &raised);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "| tree_expand | 11.000 ms | 13.200 ms | 10.124 ms | 9.900 ms | -2.2 % | within |", "| tree_expand | 20.000 ms | 24.000 ms | - | 22.000 ms | - | new step |");
    fails_with(&check(&dir), "the table does not match the steps of the head: a new step that main lists: perf-tree|tree_expand");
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
    altered(&dir, &line, &line.replace(&format!("origin/main {main}"), &format!("origin/main {head}")));
    fails_with(&check(&dir), &format!("part III: the commit {head} before \"->\" in the field compared is not a commit of main"));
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
    assert!(out.status.success(), "a run against main counts for the top of a stack: {}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn a_lower_pull_request_changed_after_the_top_of_its_stack_was_cut_fails() {
    // Skill part III, when: one run after the last change of code of the stack; the branch of the
    // top does not hold the code that the lower pull request changed after it was cut.
    let dir = repo("stack-behind");
    top_of_the_stack(&dir, PERFORMANCE);
    write(&dir, "src/a.rs", "a of the lower pull request, after the top was cut\n");
    git(&dir, &["commit", "-q", "-a", "-m", "code after the top was cut"]);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    fails_with(&check(&dir), "\n  top: does not contain the head of this pull request");
}

#[test]
fn a_branch_that_does_not_contain_the_head_does_not_count_for_the_top() {
    let dir = repo("stack-unrelated");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    altered(&dir, "table = \"\"\"", "top = 9\ntable = \"\"\"");
    git(&dir, &["switch", "-q", "main"]);
    top_of_the_stack(&dir, PERFORMANCE);
    fails_with(&check(&dir), "\n  top: does not contain the head of this pull request");
}
