//! The changes of a worktree as the program `git` tells them (FILES-83, FILES-87), in a repository
//! of the test (ADR 0049, Tests: a test that starts a program is in the root `tests/`).
use std::path::Path;
use std::{env, fs, process};
use zendo::core::shared::tree::worktree::{Change, ChangeKind};
use zendo::runtime::docs::tree_git::{changes, diff};
use zendo_test_support::test_folder;

fn kinds(changes: &[Change]) -> Vec<(String, ChangeKind)> {
    changes
        .iter()
        .map(|c| (c.rel.display().to_string(), c.kind.clone()))
        .collect()
}

fn git(dir: &Path, args: &[&str]) {
    let ok = process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

// WRITE-24: the changes of a checkout as git tells them have no backup `name~~` of zendo, new or
// committed, and no new file of the recap's diff is one; a file of the user beside it shows.
#[test]
fn the_git_status_shows_no_backup_of_zendo() {
    let wt = test_folder::own(
        env::temp_dir().join(format!("zendo-tree-git-backups-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&wt);
    fs::create_dir_all(wt.join("docs")).unwrap();
    git(&wt, &["init", "-q", "-b", "main"]);
    fs::write(wt.join("docs/a.md"), "# a\n").unwrap();
    fs::write(wt.join("docs/old.md~~"), "# old\n").unwrap();
    git(&wt, &["add", "."]);
    git(&wt, &["commit", "-q", "-m", "one"]);
    fs::write(wt.join("docs/a.md"), "# a\n\nmore\n").unwrap();
    fs::write(wt.join("docs/old.md~~"), "# old\n\nchanged\n").unwrap();
    fs::write(wt.join("docs/a.md~~"), "# a\n").unwrap();
    fs::write(wt.join("docs/new.md"), "# new\n").unwrap();
    let found = changes(&wt, None).unwrap();
    assert_eq!(
        kinds(&found),
        [
            ("docs/a.md".into(), ChangeKind::Modified),
            ("docs/new.md".into(), ChangeKind::Added)
        ]
    );
    let diffed = diff(&wt, 100_000, None);
    assert!(
        diffed.contains("new file docs/new.md") && !diffed.contains("a.md~~"),
        "{diffed}"
    );
    assert!(
        diffed.contains("docs/a.md") && !diffed.contains("old.md~~"),
        "S73-2: no hunk of a committed backup: {diffed}"
    );
    let _ = fs::remove_dir_all(&wt);
}

// WRITE-24 (S73-11, L8): a committed backup that went is no source of a move: the note with its
// text is a new file.
#[test]
fn a_committed_backup_is_no_source_of_a_move() {
    let wt = test_folder::own(
        env::temp_dir().join(format!("zendo-tree-git-backup-move-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&wt);
    fs::create_dir_all(wt.join("docs")).unwrap();
    git(&wt, &["init", "-q", "-b", "main"]);
    let text =
        "# a note with enough text that git takes it for the same file\n\nline one\nline two\n";
    fs::write(wt.join("docs/a.md~~"), text).unwrap();
    git(&wt, &["add", "."]);
    git(&wt, &["commit", "-q", "-m", "one"]);
    fs::remove_file(wt.join("docs/a.md~~")).unwrap();
    fs::write(wt.join("docs/b.md"), text).unwrap();
    git(&wt, &["add", "docs/b.md"]);
    assert_eq!(
        kinds(&changes(&wt, None).unwrap()),
        [("docs/b.md".into(), ChangeKind::Added)]
    );
    let _ = fs::remove_dir_all(&wt);
}
