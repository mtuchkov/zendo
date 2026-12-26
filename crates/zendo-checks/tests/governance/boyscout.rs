//! AGENTS.md, Boyscout review: `.githooks/boyscout.sh` checks that a pull request commits
//! `.boyscout/pr-<number>.boyscout`, in which an architect (part I, TEA) and a reviewer (part II,
//! requirements) reviewed the change and a critic agreed with each part, with no code of the pull
//! request after the review and no file that `main` holds. ADR 0041 (plan of #190, 5.2a): the
//! review also drops when `main` modified or deleted a rule file that existed at the reviewed
//! commit. Part III holds the table of `.githooks/perf-compare.sh` with no step over its gate, or
//! names the top pull request of the stack whose file holds it (`boyscout/performance.rs`).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};
use zendo_test_support::test_folder;

fn script() -> PathBuf {
    zendo_checks::at(".githooks/boyscout.sh")
}
const PR: &str = "7";
const DECISION: &str = "docs/architecture/decisions/0001-a.md";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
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

#[path = "boyscout/perf_compare.rs"]
mod perf_compare;
#[path = "boyscout/performance.rs"]
mod performance;

/// A repository of its own: `main` with code and the evidence of an earlier pull request, and the
/// branch `work` with a change of code.
fn repo(name: &str) -> PathBuf {
    repo_with(name, REFERENCES, REFERENCES)
}

/// The repository of `repo`, with the table of references `of_main` on `main` and `of_work` on
/// `work` (no file for "").
fn repo_with(name: &str, of_main: &str, of_work: &str) -> PathBuf {
    repo_with_main_at(name, REFERENCES_PATH, of_main, of_work)
}

/// The repository of `repo_with`, with the table of references of `main` in the file `main_at`.
fn repo_with_main_at(name: &str, main_at: &str, of_main: &str, of_work: &str) -> PathBuf {
    let dir = test_folder::own(
        env::temp_dir().join(format!("zendo-boyscout-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q", "-b", "main"]);
    write(&dir, "src/a.rs", "a\n");
    write(&dir, "src/b.rs", "b\n");
    write(&dir, ".boyscout/.gitkeep", "");
    write(&dir, ".boyscout/pr-1.boyscout", "pr = 1\n");
    write(
        &dir,
        "AGENTS.md",
        "# Rules\n\nThe agent shall test first.\n",
    );
    write(
        &dir,
        "docs/zendo/internals/core.md",
        "# Core\n\nThe core shall do no IO.\n",
    );
    write(
        &dir,
        DECISION,
        "---\nstatus: draft\n---\n\n# 0001 A decision\n\nThe check shall drop a review.\n",
    );
    write(&dir, "docs/zendo/x.md", "# X\n\nThe system shall show x.\n");
    references_at(&dir, main_at, of_main);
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
    references_at(dir, REFERENCES_PATH, text);
}

/// The table of references `text` in the file `at` of the work tree of `dir`, or no file for "".
fn references_at(dir: &Path, at: &str, text: &str) {
    if text.is_empty() {
        let _ = fs::remove_file(dir.join(at));
    } else {
        write(dir, at, text);
    }
}

/// The table of references of the perf tests of the repository: the steps that part III shall
/// have a row for.
const REFERENCES_PATH: &str = "crates/zendo-runtime/src/runtime/terminal_perf_reference_tests.rs";
/// The table of references of a commit from before the move of the platform of the runtime (#363).
const REFERENCES_BEFORE_THE_PLATFORM: &str = "src/runtime/terminal_perf_reference_tests.rs";
const REFERENCES: &str = "const REFERENCE: [(&str, &str, u64); 3] = [\n    (\"perf-document-10-mb\", \"open\", 2), // 1,371 us\n    (\"perf-tree\", \"tree_open\", 1),           // 970 us\n    (\"perf-tree\", \"tree_expand\", 11),        // 10,124 us\n];\n";

/// Part III of the evidence: the table of `.githooks/perf-compare.sh`, every step within its gate;
/// `measured` puts in the commits of the run.
const PERFORMANCE: &str = "\n[performance]\ncompared = \"origin/main 31f37065 -> HEAD 5b86915d\"\ntable = \"\"\"\n| test | step | reference | gate | origin/main | HEAD | change | verdict |\n|---|---|---|---|---|---|---|---|\n| perf-tree | tree_open | 1.000 ms | 1.200 ms | 0.970 ms | 1.110 ms | +14.4 % | within |\n| perf-tree | tree_expand | 11.000 ms | 13.200 ms | 10.124 ms | 9.900 ms | -2.2 % | within |\n| perf-document-10-mb | open | 2.000 ms | 2.400 ms | 1.371 ms | 0.980 ms | -28.5 % | lower the reference |\n\"\"\"\n";

/// The part III `table` with the commits of a run of `.githooks/perf-compare.sh origin/main HEAD`
/// at the head of `dir`: `main` and the head.
fn measured(dir: &Path, table: &str) -> String {
    let main = git(dir, &["rev-parse", "--short", "main"]);
    let head = git(dir, &["rev-parse", "--short", "HEAD"]);
    table
        .replace("origin/main 31f37065", &format!("origin/main {main}"))
        .replace("-> HEAD 5b86915d", &format!("-> HEAD {head}"))
}

/// The line of the field `compared` of the evidence of the pull request.
fn compared(dir: &Path) -> String {
    let text = fs::read_to_string(zendo_checks::at(
        dir.join(format!(".boyscout/pr-{PR}.boyscout")),
    ))
    .unwrap();
    text.lines()
        .find(|line| line.starts_with("compared = "))
        .unwrap()
        .to_string()
}

/// The evidence of a review of `reviewed`, with the critic of part II, part III of a run at the
/// head, and `rest` after the parts; the file of `main` goes.
fn evidence(dir: &Path, reviewed: &str, critic: &str, rest: &str) {
    let _ = fs::remove_file(dir.join(".boyscout/pr-1.boyscout"));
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
    Command::new("sh")
        .arg(script())
        .args([PR, &head, base])
        .current_dir(dir)
        .output()
        .unwrap()
}

fn fails_with(out: &Output, text: &str) {
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success() && err.contains(text),
        "the check should fail with {text:?}: {err}"
    );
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
    evidence(
        &dir,
        &reviewed,
        "agreed",
        "\n[[finding]]\nid = \"B-1\"\npart = \"tea\"\nseverity = \"low\"\noutcome = \"fixed\"\n",
    );
    let out = check(&dir);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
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
    evidence(
        &dir,
        &reviewed,
        "agreed",
        "\n[[finding]]\nid = \"B-1\"\nseverity = \"low\"\noutcome = \"fixed\"\n",
    );
    fails_with(&check(&dir), "with a part");
}

#[test]
fn a_finding_without_an_outcome_fails() {
    let dir = repo("outcome");
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(
        &dir,
        &reviewed,
        "agreed",
        "\n[[finding]]\nid = \"B-1\"\npart = \"tea\"\nseverity = \"low\"\noutcome = \"fixed\"\n\n[[finding]]\nid = \"B-2\"\npart = \"requirements\"\nseverity = \"low\"\n",
    );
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
    write(
        &dir,
        "docs/zendo/a.md",
        "a requirement, written after the review\n",
    );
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
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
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
    let text = fs::read_to_string(zendo_checks::at(&path)).unwrap();
    assert!(text.contains(from), "{from:?} in {text}");
    fs::write(&path, text.replacen(from, to, 1)).unwrap();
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
    altered(
        &dir,
        "reviewed = \"\"",
        "reviewed = \"0123456789abcdef0123456789abcdef01234567\"",
    );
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
    evidence(
        &dir,
        &reviewed,
        "agreed",
        "\n[[finding]]\nid = \"B-1\"\npart = \"tea\"\noutcome = \"fixed\"\n",
    );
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
    let merged = Command::new("git")
        .arg("-C")
        .arg(&dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "merge",
            "-q",
            "--no-edit",
            "main",
        ])
        .output()
        .unwrap();
    assert!(!merged.status.success(), "the merge has a conflict");
    write(&dir, "src/a.rs", "a of the pull request and of main\n");
    git(&dir, &["commit", "-q", "-a", "-m", "merge main"]);
    fails_with(&check(&dir), "after the review");
}

/// `main` writes `text` into `rel`, or deletes it for `None`, in a commit of its own, and the branch
/// `work` merges `main`. The id of the commit of `main`.
fn main_changes(dir: &Path, rel: &str, text: Option<&str>) -> String {
    git(dir, &["switch", "-q", "main"]);
    match text {
        Some(text) => write(dir, rel, text),
        None => fs::remove_file(dir.join(rel)).unwrap(),
    }
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", "main changes a file"]);
    let commit = git(dir, &["rev-parse", "HEAD"]);
    git(dir, &["switch", "-q", "work"]);
    git(dir, &["merge", "-q", "--no-edit", "main"]);
    commit
}

/// A pull request with the evidence of an agreed review of its head.
fn reviewed_repo(name: &str) -> PathBuf {
    let dir = repo(name);
    let reviewed = git(&dir, &["rev-parse", "HEAD"]);
    evidence(&dir, &reviewed, "agreed", "");
    dir
}

fn passes(out: &Output) {
    assert!(
        out.status.success(),
        "the check should pass: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_rule_file_that_main_modifies_after_the_review_drops_it() {
    // ADR 0041: AGENTS.md, a file of docs/zendo/internals/ and the text of a decision record.
    for (name, rel, text) in [
        (
            "rule-agents",
            "AGENTS.md",
            "# Rules\n\nThe agent shall test first, always.\n",
        ),
        (
            "rule-internals",
            "docs/zendo/internals/core.md",
            "# Core\n\nThe core shall do no IO at all.\n",
        ),
        (
            "rule-decision",
            DECISION,
            "---\nstatus: draft\n---\n\n# 0001 A decision\n\nThe check shall keep a review.\n",
        ),
    ] {
        let dir = reviewed_repo(name);
        let commit = main_changes(&dir, rel, Some(text));
        let out = check(&dir);
        fails_with(&out, rel);
        fails_with(&out, &commit);
    }
}

#[test]
fn a_rule_file_that_main_deletes_after_the_review_drops_it() {
    let dir = reviewed_repo("rule-deleted");
    let commit = main_changes(&dir, DECISION, None);
    let out = check(&dir);
    fails_with(&out, DECISION);
    fails_with(&out, &commit);
}

#[test]
fn a_decision_record_that_main_adds_after_the_review_keeps_it() {
    // ADR 0041: a new file changes no rule that the review saw, also when main edits it again.
    let dir = reviewed_repo("rule-new");
    let rel = "docs/architecture/decisions/0002-b.md";
    main_changes(
        &dir,
        rel,
        Some("---\nstatus: draft\n---\n\n# 0002 B\n\nThe system shall b.\n"),
    );
    main_changes(
        &dir,
        rel,
        Some("---\nstatus: draft\n---\n\n# 0002 B\n\nThe system shall do b.\n"),
    );
    passes(&check(&dir));
}

#[test]
fn a_change_of_only_the_front_matter_of_a_decision_record_keeps_the_review() {
    let dir = reviewed_repo("rule-front-matter");
    main_changes(
        &dir,
        DECISION,
        Some(
            "---\nstatus: approved\napproved: 2026-12-12\n---\n\n# 0001 A decision\n\nThe check shall drop a review.\n",
        ),
    );
    passes(&check(&dir));
}

#[test]
fn a_change_of_another_file_of_docs_on_main_keeps_the_review() {
    let dir = reviewed_repo("rule-other-docs");
    main_changes(
        &dir,
        "docs/zendo/x.md",
        Some("# X\n\nThe system shall show x and y.\n"),
    );
    passes(&check(&dir));
}

/// The evidence of an agreed review of the head of `work`, as it is now.
fn review(dir: &Path) {
    let reviewed = git(dir, &["rev-parse", "HEAD"]);
    evidence(dir, &reviewed, "agreed", "");
}

#[test]
fn a_rule_file_with_a_name_out_of_ascii_that_main_modifies_drops_the_review() {
    // git quotes such a name in its output (core.quotePath); the check reads it unquoted.
    let dir = repo("rule-non-ascii");
    let rel = "docs/architecture/decisions/0002-é.md";
    main_changes(
        &dir,
        rel,
        Some("---\nstatus: draft\n---\n\n# 0002 É\n\nThe system shall é.\n"),
    );
    review(&dir);
    let commit = main_changes(
        &dir,
        rel,
        Some("---\nstatus: draft\n---\n\n# 0002 É\n\nThe system shall do é.\n"),
    );
    let out = check(&dir);
    fails_with(&out, rel);
    fails_with(&out, &commit);
}

#[test]
fn a_rule_file_that_main_renames_after_the_review_drops_it() {
    // ADR 0041 counts a rename: the file of the reviewed commit is gone.
    let dir = reviewed_repo("rule-renamed");
    git(&dir, &["switch", "-q", "main"]);
    git(
        &dir,
        &["mv", DECISION, "docs/architecture/decisions/0001-b.md"],
    );
    git(
        &dir,
        &["commit", "-q", "-m", "main renames a decision record"],
    );
    let commit = git(&dir, &["rev-parse", "HEAD"]);
    git(&dir, &["switch", "-q", "work"]);
    git(&dir, &["merge", "-q", "--no-edit", "main"]);
    let out = check(&dir);
    fails_with(&out, DECISION);
    fails_with(&out, &commit);
}

#[test]
fn a_rule_change_that_the_branch_merged_before_the_review_keeps_it() {
    // ADR 0041: only a commit of main that the reviewed commit does not hold counts.
    let dir = repo("rule-merged-before");
    main_changes(
        &dir,
        "AGENTS.md",
        Some("# Rules\n\nThe agent shall test first, always.\n"),
    );
    review(&dir);
    passes(&check(&dir));
}

#[test]
fn a_docs_file_with_a_name_out_of_ascii_changed_after_the_review_fails() {
    let dir = reviewed_repo("docs-non-ascii");
    write(
        &dir,
        "docs/zendo/é.md",
        "a requirement, written after the review\n",
    );
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "late docs"]);
    fails_with(&check(&dir), "docs/zendo/é.md");
}

#[test]
fn a_docs_file_with_a_space_in_its_name_changed_after_the_review_fails() {
    let dir = reviewed_repo("docs-space");
    write(
        &dir,
        "docs/zendo/a b.md",
        "a requirement, written after the review\n",
    );
    git(&dir, &["add", "-A"]);
    git(&dir, &["commit", "-q", "-m", "late docs"]);
    fails_with(&check(&dir), "docs/zendo/a b.md");
}
