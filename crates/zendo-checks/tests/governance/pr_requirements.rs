//! `.githooks/pr-requirements.sh` (AGENTS.md, "Architecture: the core and the runtime" and
//! "Commits"): the description of each pull request to `main` has the section `## Architecture`,
//! the architecture note of `docs/guides/templates/architecture-note.md`, with text other than an
//! HTML comment; a pull request that closes a Feature or a Task also has the section
//! `## Requirement changes`, whose items name a requirement ID and a specification file that the
//! pull request changes. `--body <file>` checks a description with no network; with the number of
//! a pull request, the script reads the same facts with `gh`, here a `gh` of the test.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};
use zendo_test_support::test_folder;

fn script() -> PathBuf {
    zendo_checks::at(".githooks/pr-requirements.sh")
}

/// An architecture note with text.
const NOTE: &str =
    "## Architecture\n\n### Verdict\n\nKeeps the architecture: the change touches no code.\n";

/// The item of a change of requirement FILES-13 in its specification.
const ITEM: &str =
    "- FILES-13 (docs/zendo/files/files-actions.md): f2 renames in the row of the tree.\n";

/// The section of a pull request that changes requirement FILES-13.
fn requirements() -> String {
    format!("## Requirement changes\n\n{ITEM}")
}

/// A folder of its own for the test `name`, empty: without what an earlier run left.
fn folder(name: &str) -> PathBuf {
    let dir = test_folder::own(env::temp_dir().join(format!(
        "zendo-pr-requirements-{name}-{}",
        test_folder::tag()
    )));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The check of the description `body` with the arguments `rest` after `--body <file>`.
fn check(dir: &Path, body: &str, rest: &[&str]) -> Output {
    let file = dir.join("body.md");
    fs::write(&file, body).unwrap();
    Command::new("sh")
        .arg(script())
        .arg("--body")
        .arg(&file)
        .args(rest)
        .output()
        .unwrap()
}

/// The check of `body` for a pull request that closes a Task and changes the files `changed`.
fn check_task(dir: &Path, body: &str, changed: &str) -> Output {
    let file = dir.join("changed.txt");
    fs::write(&file, changed).unwrap();
    let file = file.to_str().unwrap().to_string();
    check(dir, body, &["--closes", "#5 (Task)", "--changed", &file])
}

fn passes(out: &Output, what: &str) {
    assert!(
        out.status.success(),
        "{what} should pass: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

fn fails_with(out: &Output, what: &str, said: &str) {
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{what} should fail");
    assert!(
        err.contains(said),
        "{what}: the failure should say {said:?}: {err}"
    );
}

#[test]
fn a_description_with_an_architecture_note_passes() {
    let dir = folder("note");
    passes(
        &check(&dir, &format!("Motivation.\n\n{NOTE}"), &[]),
        "a note",
    );
}

#[test]
fn a_description_without_the_architecture_section_fails() {
    let dir = folder("no-section");
    let out = check(&dir, "## Motivation\n\nA change.\n", &[]);
    fails_with(&out, "a description without the section", "## Architecture");
}

#[test]
fn an_empty_architecture_section_fails() {
    let dir = folder("empty");
    let body = "## Architecture\n\n  \n## Result\n\nA result.\n";
    fails_with(
        &check(&dir, body, &[]),
        "an empty section",
        "## Architecture",
    );
}

/// A comment of one line, of several lines, or with no end is no text: Markdown shows none of it.
#[test]
fn an_architecture_section_with_only_a_comment_fails() {
    let dir = folder("comment");
    let bodies = [
        "## Architecture\n\n<!-- the note -->\n",
        "## Architecture\n<!-- the note,\nover two lines -->\n<!---->\n## Result\n\nA result.\n",
        "## Architecture\n\n<!-- a comment with no end\n\nKeeps.\n",
    ];
    for body in bodies {
        fails_with(&check(&dir, body, &[]), body, "## Architecture");
    }
}

/// The parts of the note are headings `###`; a heading `##` ends the section, so a note pasted with
/// its parts at the level `##` leaves the section empty.
#[test]
fn a_note_with_parts_at_the_level_of_the_section_fails() {
    let dir = folder("level");
    let body = "## Architecture\n\n## Verdict\n\nKeeps.\n";
    fails_with(
        &check(&dir, body, &[]),
        "parts at level ##",
        "## Architecture",
    );
}

#[test]
fn a_heading_in_a_comment_is_no_section() {
    let dir = folder("heading-in-comment");
    let body = "<!--\n## Architecture\n\nKeeps.\n-->\n";
    fails_with(
        &check(&dir, body, &[]),
        "a commented section",
        "## Architecture",
    );
}

/// The template of the pull requests asks for the note; as it is, with only its comments, it fails.
#[test]
fn the_template_of_the_pull_requests_fails_until_its_note_is_written() {
    let dir = folder("template");
    let path = zendo_checks::at(".github/pull_request_template.md");
    let template = fs::read_to_string(&path).unwrap();
    assert!(
        template.contains("\n## Architecture\n"),
        "the template should have the section"
    );
    fails_with(
        &check(&dir, &template, &[]),
        "the template",
        "## Architecture",
    );
    let filled = template.replace("## Architecture\n", &format!("{NOTE}\n"));
    passes(&check(&dir, &filled, &[]), "the template with a note");
}

#[test]
fn a_task_with_its_requirement_changes_passes() {
    let dir = folder("task");
    let body = format!("{NOTE}\n{}", requirements());
    let changed = "src/a.rs\ndocs/zendo/files/files-actions.md\n";
    passes(&check_task(&dir, &body, changed), "a Task with its changes");
}

#[test]
fn a_task_without_requirement_changes_fails() {
    let dir = folder("task-none");
    let out = check_task(&dir, NOTE, "docs/zendo/files/files-actions.md\n");
    fails_with(&out, "a Task without the section", "## Requirement changes");
}

#[test]
fn a_task_that_names_a_file_it_does_not_change_fails() {
    let dir = folder("task-unchanged");
    let body = format!("{NOTE}\n{}", requirements());
    let out = check_task(&dir, &body, "src/a.rs\n");
    fails_with(&out, "an unchanged file", "files-actions.md is named");
}

/// The example item of the template stands in a comment: it is no item.
#[test]
fn a_requirement_item_in_a_comment_is_no_item() {
    let dir = folder("task-comment");
    let body = format!("{NOTE}\n## Requirement changes\n\n<!--\n{ITEM}-->\n");
    let out = check_task(&dir, &body, "docs/zendo/files/files-actions.md\n");
    fails_with(&out, "a commented item", "## Requirement changes");
}

#[test]
fn a_task_needs_the_architecture_note_too() {
    let dir = folder("task-no-note");
    let out = check_task(&dir, &requirements(), "docs/zendo/files/files-actions.md\n");
    fails_with(&out, "a Task without a note", "## Architecture");
}

/// A `gh` of the test in `dir/bin`: the description `body`, no closed issue, and no network.
fn fake_gh(dir: &Path, body: &str) -> PathBuf {
    let bin = dir.join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(dir.join("body.md"), body).unwrap();
    let gh = format!(
        "#!/bin/sh\ncase \"$*\" in\n*\"--json body\"*) cat '{}' ;;\n*closingIssuesReferences*) ;;\n*) echo \"gh of the test: $*\" >&2; exit 1 ;;\nesac\n",
        dir.join("body.md").display()
    );
    let path = bin.join("gh");
    fs::write(&path, gh).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    bin
}

/// The check of pull request 7 through the `gh` of `bin`.
fn check_pr(bin: &Path) -> Output {
    let path = format!("{}:{}", bin.display(), env::var("PATH").unwrap_or_default());
    Command::new("sh")
        .arg(script())
        .arg("7")
        .env("PATH", path)
        .env("GITHUB_REPOSITORY", "owner/repo")
        .output()
        .unwrap()
}

#[test]
fn a_pull_request_read_with_gh_needs_the_note() {
    let dir = folder("gh");
    let bin = fake_gh(&dir, "## Motivation\n\nA change.\n");
    fails_with(
        &check_pr(&bin),
        "a pull request without a note",
        "## Architecture",
    );
    let bin = fake_gh(&dir, NOTE);
    passes(&check_pr(&bin), "a pull request with a note");
}
