//! The look at the disk, with real files and a repository that the program `git` makes (ADR 0049,
//! Tests: a test that starts a program is in the root `tests/`).
use std::os::unix::fs as unix_fs;
use std::path::{Path, PathBuf};
use std::{env, fs as std_fs, process};
use zendo::core::shared::disk::Look;
use zendo::runtime::docs::disk_look::look;
use zendo_test_support::test_folder;

/// A repository of its own for a test, without what an earlier run left.
fn repo(name: &str) -> PathBuf {
    let root =
        test_folder::own(env::temp_dir().join(format!("zendo-disk-{name}-{}", test_folder::tag())));
    let _ = std_fs::remove_dir_all(&root);
    std_fs::create_dir_all(root.join("docs")).unwrap();
    let ok = process::Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(&root)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git init");
    root
}

// ZENDO-8: the look takes a folder for a repository only as git does: an empty `.git` folder is
// no repository.
#[test]
fn the_look_sees_a_repository_as_git_does() {
    let root = repo("look-repo");
    let seen = |root: &Path| {
        look(&Look {
            root: root.to_path_buf(),
            notes: root.join("docs/notes"),
            ..Look::default()
        })
        .repo
    };
    assert!(seen(&root), "a repository of git");
    let empty = root.join("empty");
    std_fs::create_dir_all(empty.join(".git")).unwrap();
    assert!(!seen(&empty), "an empty .git folder");
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-24, WRITE-17 (S71-27): the look counts no backup `name~~` as a note: it names the files
// whose backup is there, of the notes and of the open document, so that the core tells the end of
// a write of a second zendo; the `name~` of another editor is neither.
#[test]
fn the_look_tells_the_backups_apart_from_the_notes() {
    let root = repo("look-backups");
    std_fs::create_dir_all(root.join("docs/notes")).unwrap();
    std_fs::write(root.join("docs/notes/a.md"), "# a\n").unwrap();
    std_fs::write(root.join("docs/plan.md"), "# plan\n").unwrap();
    let open = Some(root.join("docs/plan.md"));
    let seen = |root: &Path| {
        look(&Look {
            root: root.to_path_buf(),
            notes: root.join("docs/notes"),
            open: open.clone(),
            ..Look::default()
        })
    };
    let before = seen(&root);
    assert!(before.backups.is_empty());
    std_fs::write(root.join("docs/notes/a.md~"), "emacs").unwrap();
    std_fs::write(root.join("docs/notes/a.md~~"), "# a\n").unwrap();
    std_fs::write(root.join("docs/notes/gone.md~~"), "# gone\n").unwrap();
    std_fs::write(root.join("docs/plan.md~~"), "# plan\n").unwrap();
    let during = seen(&root);
    assert_eq!(during.notes, before.notes, "no backup is a note");
    let files: Vec<PathBuf> = ["docs/notes/a.md", "docs/notes/gone.md", "docs/plan.md"]
        .iter()
        .map(|f| root.join(f))
        .collect();
    assert_eq!(during.backups.into_keys().collect::<Vec<_>>(), files);
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-28: the stamp of a backup changes when its file changes, so that a look tells it.
#[test]
fn the_stamp_of_a_backup_follows_its_file() {
    let root = repo("look-stamps");
    std_fs::create_dir_all(root.join("docs/notes")).unwrap();
    std_fs::write(root.join("docs/notes/a.md"), "# a\n").unwrap();
    std_fs::write(root.join("docs/notes/a.md~~"), "# a\n").unwrap();
    let seen = || {
        look(&Look {
            root: root.clone(),
            notes: root.join("docs/notes"),
            ..Look::default()
        })
        .backups
    };
    let before = seen();
    assert_eq!(before.len(), 1);
    std_fs::write(root.join("docs/notes/a.md"), "# a changed\n").unwrap();
    assert_ne!(seen(), before, "a longer file has another stamp");
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-23 (W72-5): the backup of an open document that is a link is beside the file that the
// link names: the look finds it.
#[test]
fn the_look_finds_the_backup_of_a_linked_open_document() {
    let root = repo("look-link-backup");
    std_fs::create_dir_all(root.join("docs/notes")).unwrap();
    std_fs::create_dir_all(root.join("away")).unwrap();
    std_fs::write(root.join("away/plan.md"), "# plan\n").unwrap();
    unix_fs::symlink(root.join("away/plan.md"), root.join("docs/plan.md")).unwrap();
    std_fs::write(root.join("away/plan.md~~"), "# plan\n").unwrap();
    let open = Some(root.join("docs/plan.md"));
    let seen = look(&Look {
        root: root.clone(),
        notes: root.join("docs/notes"),
        open,
        ..Look::default()
    });
    assert_eq!(
        seen.backups.into_keys().collect::<Vec<_>>(),
        [root.join("docs/plan.md")]
    );
    let _ = std_fs::remove_dir_all(&root);
}

// TABS-22: the look stamps each file that it lists to stamp: when it changed last and how long it
// is, or none where it is not there; an edit of the same file gives another stamp.
#[test]
fn the_look_stamps_the_files_that_it_lists() {
    let root = repo("stamps");
    let rules = root.join(".gitignore");
    std_fs::write(&rules, "/target\n").unwrap();
    let missing = root.join("docs/.gitignore");
    let stamps = || {
        look(&Look {
            root: root.clone(),
            notes: root.join("docs/notes"),
            stamp: vec![rules.clone(), missing.clone()],
            ..Look::default()
        })
        .stamps
    };
    let before = stamps();
    assert_eq!(
        before.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>(),
        [rules.clone(), missing.clone()]
    );
    assert_eq!(before[0].1.map(|(_, len)| len), Some(8));
    assert_eq!(before[1].1, None, "a file that is not there");
    std_fs::write(&rules, "*.gen.md\n").unwrap();
    assert_ne!(stamps()[0].1, before[0].1, "the edit of the same file");
    assert_eq!(
        look(&Look {
            root: root.clone(),
            notes: root.join("docs/notes"),
            ..Look::default()
        })
        .stamps,
        [],
        "no file to stamp"
    );
    let _ = std_fs::remove_dir_all(&root);
}

// WRITE-40, WRITE-24: a `name~~` that is a link to no file is no backup: the look lists it neither
// for a note nor for the open document.
#[test]
fn the_look_lists_no_backup_link_to_no_file() {
    let root = repo("look-link-to-no-file");
    std_fs::create_dir_all(root.join("docs/notes")).unwrap();
    std_fs::write(root.join("docs/notes/a.md"), "# a\n").unwrap();
    std_fs::write(root.join("docs/plan.md"), "# plan\n").unwrap();
    unix_fs::symlink(root.join("gone"), root.join("docs/notes/a.md~~")).unwrap();
    unix_fs::symlink(root.join("gone"), root.join("docs/plan.md~~")).unwrap();
    let open = Some(root.join("docs/plan.md"));
    let seen = look(&Look {
        root: root.clone(),
        notes: root.join("docs/notes"),
        open,
        ..Look::default()
    });
    assert!(seen.backups.is_empty(), "{:?}", seen.backups);
    let _ = std_fs::remove_dir_all(&root);
}
