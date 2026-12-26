//! The changes of a worktree as git tells them (FILES-83, FILES-87).
use super::{Change, ChangeKind, Link, Path, changes, diff, parse, with_new};
use std::{env, fs, process};
use zendo_test_support::test_folder;

fn kinds(changes: &[Change]) -> Vec<(String, ChangeKind)> {
    changes
        .iter()
        .map(|c| (c.rel.display().to_string(), c.kind.clone()))
        .collect()
}

// FILES-111, FILES-114, FILES-115: a changed submodule gives the commit that the base records,
// a new one none, and a deleted one no link.
#[test]
fn a_submodule_of_the_diff_gives_its_recorded_commit() {
    let (found, links) = parse(
        ":160000 160000 aaa 000 M\0lib\0:000000 160000 000 bbb A\0new\0:160000 000000 ccc 000 D\0gone\0",
    );
    assert_eq!(
        kinds(&found),
        [
            ("lib".into(), ChangeKind::Modified),
            ("new".into(), ChangeKind::Added),
            ("gone".into(), ChangeKind::Deleted)
        ]
    );
    assert_eq!(
        links,
        [
            Link {
                rel: "lib".into(),
                base: Some("aaa".into())
            },
            Link {
                rel: "new".into(),
                base: None
            }
        ]
    );
}

// FILES-87: with `-z` each path comes as it is, also with a quote or a tab in it, and a move gives
// its two places (the review of W1, W1-7).
#[test]
fn the_output_of_git_gives_each_path_as_it_is() {
    let line = |status: &str| format!(":100644 100644 {0} {0} {status}", "0".repeat(40));
    let out = [
        "R100",
        "\0q\"q.md\0r\tr.md\0",
        "M",
        "\0a b.md\0",
        "D",
        "\0gone.md\0",
        "C90",
        "\0src.md\0copy.md\0",
        "A",
        "\0new.md\0",
    ]
    .chunks(2)
    .map(|p| line(p[0]) + p[1])
    .collect::<String>();
    let (found, links) = parse(&out);
    assert!(links.is_empty(), "FILES-111: no submodule");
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
    let (moved, _) = parse(":100644 100644 a b R100\0k.md\0k2.md\0");
    let found = with_new(moved, vec!["k.md".into(), "x.md".into()]);
    assert_eq!(
        kinds(&found),
        [
            ("k.md".into(), ChangeKind::Added),
            ("k2.md".into(), ChangeKind::Added),
            ("x.md".into(), ChangeKind::Added)
        ]
    );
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
