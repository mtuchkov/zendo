//! AGENTS.md, Handoffs: `main` has no handoff. A work branch can hold the handoff of its
//! unfinished work in `.agents/handoffs`; the last commit of the work deletes it. The check
//! counts on `main` and in a pull request to `main`, where `cargo test` runs for each push.

use std::path::Path;
use std::{env, fs, process};
use zendo_test_support::test_folder;

/// The check counts: the base of the pull request is `main`, the pushed branch is `main`, or
/// the checkout is on `main`.
fn for_main(base: Option<&str>, pushed: Option<&str>, branch: Option<&str>) -> bool {
    base == Some("main") || pushed == Some("refs/heads/main") || branch == Some("main")
}

/// The files of the handoffs folder `dir`, without the file that keeps the folder in git.
fn handoffs(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(zendo_checks::at(dir))
        .into_iter()
        .flatten()
        .flatten();
    let mut names: Vec<String> = entries
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name != ".gitkeep")
        .collect();
    names.sort();
    names
}

/// The branch of the checkout, as git names it; a detached head has none.
fn branch_of(root: &Path) -> Option<String> {
    let out = process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--abbrev-ref", "HEAD"])
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
        .filter(|name| out.status.success() && !name.is_empty() && name != "HEAD")
}

#[test]
fn the_check_counts_for_main_and_for_a_pull_request_to_main() {
    assert!(
        for_main(Some("main"), Some("refs/pull/7/merge"), None),
        "a pull request to main"
    );
    assert!(
        for_main(None, Some("refs/heads/main"), None),
        "a push to main"
    );
    assert!(for_main(None, None, Some("main")), "a checkout of main");
    assert!(
        !for_main(
            None,
            Some("refs/heads/tea-architecture"),
            Some("tea-architecture")
        ),
        "a work branch keeps its handoff"
    );
    assert!(
        !for_main(Some("release"), None, Some("work")),
        "a pull request to another branch"
    );
    assert!(!for_main(None, None, None));
}

#[test]
fn a_folder_with_only_its_keep_file_has_no_handoff() {
    let dir =
        test_folder::own(env::temp_dir().join(format!("zendo-handoffs-{}", test_folder::tag())));
    let _ = fs::remove_dir_all(&dir);
    assert!(handoffs(&dir).is_empty(), "no folder: no handoff");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join(".gitkeep"), "").unwrap();
    assert!(handoffs(&dir).is_empty());
    fs::write(dir.join("work.md"), "# Handoff\n").unwrap();
    assert_eq!(handoffs(&dir), ["work.md"]);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn main_has_no_handoff() {
    let root = zendo_checks::root();
    let (base, pushed) = (
        env::var("GITHUB_BASE_REF").ok(),
        env::var("GITHUB_REF").ok(),
    );
    if !for_main(
        base.as_deref(),
        pushed.as_deref(),
        branch_of(root).as_deref(),
    ) {
        return;
    }
    let left = handoffs(&root.join(".agents/handoffs"));
    assert!(
        left.is_empty(),
        "main has no handoff: the last commit of the work deletes it. Left in .agents/handoffs: {left:?}"
    );
}
