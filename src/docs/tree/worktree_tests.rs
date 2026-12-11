//! The changes of a worktree as git tells them (FILES-83, FILES-87).
use super::*;

fn kinds(changes: &[Change]) -> Vec<(String, ChangeKind)> {
    changes.iter().map(|c| (c.rel.display().to_string(), c.kind.clone())).collect()
}

// FILES-87: with `-z` each path comes as it is, also with a quote or a tab in it, and a move gives
// its two places (the review of W1, W1-7).
#[test]
fn the_output_of_git_gives_each_path_as_it_is() {
    let found = parse("R100\0q\"q.md\0r\tr.md\0M\0a b.md\0D\0gone.md\0C90\0src.md\0copy.md\0A\0new.md\0");
    assert_eq!(
        kinds(&found),
        [
            ("q\"q.md".into(), ChangeKind::MovedTo("r\tr.md".into())),
            ("r\tr.md".into(), ChangeKind::MovedFrom("q\"q.md".into())),
            ("a b.md".into(), ChangeKind::Modified),
            ("gone.md".into(), ChangeKind::Deleted),
            ("copy.md".into(), ChangeKind::Added),
            ("new.md".into(), ChangeKind::Added),
        ]
    );
}

// FILES-83, FILES-87: a new file at the old place of a move is a new file, and the move is a deleted
// and a new file then (the review of W1, W1-6).
#[test]
fn a_new_file_at_the_old_place_of_a_move_is_new() {
    let found = with_new(parse("R100\0k.md\0k2.md\0"), vec!["k.md".into(), "x.md".into()]);
    assert_eq!(kinds(&found), [("k.md".into(), ChangeKind::Added), ("k2.md".into(), ChangeKind::Added), ("x.md".into(), ChangeKind::Added)]);
}

fn git(dir: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).current_dir(dir).output().unwrap().status.success();
    assert!(ok, "git {args:?}");
}

// WRITE-24: the changes of a checkout as git tells them have no backup `name~~` of zendo, new or
// committed, and no new file of the recap's diff is one; a file of the user beside it shows.
#[test]
fn the_git_status_shows_no_backup_of_zendo() {
    let wt = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-tree-git-backups-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&wt);
    std::fs::create_dir_all(wt.join("docs")).unwrap();
    git(&wt, &["init", "-q", "-b", "main"]);
    std::fs::write(wt.join("docs/a.md"), "# a\n").unwrap();
    std::fs::write(wt.join("docs/old.md~~"), "# old\n").unwrap();
    git(&wt, &["add", "."]);
    git(&wt, &["commit", "-q", "-m", "one"]);
    std::fs::write(wt.join("docs/a.md"), "# a\n\nmore\n").unwrap();
    std::fs::write(wt.join("docs/old.md~~"), "# old\n\nchanged\n").unwrap();
    std::fs::write(wt.join("docs/a.md~~"), "# a\n").unwrap();
    std::fs::write(wt.join("docs/new.md"), "# new\n").unwrap();
    let found = changes(&wt, None).unwrap();
    assert_eq!(kinds(&found), [("docs/a.md".into(), ChangeKind::Modified), ("docs/new.md".into(), ChangeKind::Added)]);
    let diffed = diff(&wt, 100_000, None);
    assert!(diffed.contains("new file docs/new.md") && !diffed.contains("a.md~~"), "{diffed}");
    assert!(diffed.contains("docs/a.md") && !diffed.contains("old.md~~"), "S73-2: no hunk of a committed backup: {diffed}");
    let _ = std::fs::remove_dir_all(&wt);
}

// WRITE-24 (S73-11, L8): a committed backup that went is no source of a move: the note with its
// text is a new file.
#[test]
fn a_committed_backup_is_no_source_of_a_move() {
    let wt = crate::runtime::test_folder::own(std::env::temp_dir().join(format!("zendo-tree-git-backup-move-{}", crate::runtime::test_folder::tag())));
    let _ = std::fs::remove_dir_all(&wt);
    std::fs::create_dir_all(wt.join("docs")).unwrap();
    git(&wt, &["init", "-q", "-b", "main"]);
    let text = "# a note with enough text that git takes it for the same file\n\nline one\nline two\n";
    std::fs::write(wt.join("docs/a.md~~"), text).unwrap();
    git(&wt, &["add", "."]);
    git(&wt, &["commit", "-q", "-m", "one"]);
    std::fs::remove_file(wt.join("docs/a.md~~")).unwrap();
    std::fs::write(wt.join("docs/b.md"), text).unwrap();
    git(&wt, &["add", "docs/b.md"]);
    assert_eq!(kinds(&changes(&wt, None).unwrap()), [("docs/b.md".into(), ChangeKind::Added)]);
    let _ = std::fs::remove_dir_all(&wt);
}
