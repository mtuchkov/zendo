//! The count and the delete of a folder with all that it holds, on the disk.
use super::{count, delete_all};
use crate::core::app::Refusal;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;
use std::{env, fs};
use zendo_test_support::test_folder;

/// A repository of the test `name` with the folder `docs/x`: `a.md`, `sub/b.md`, a file that
/// `.gitignore` names, a hidden file, a file that is not text, and an empty folder; beside it
/// `docs/keep.md`, and `outside.md` at the root.
fn repo(name: &str) -> (PathBuf, PathBuf) {
    let root = test_folder::temp(name);
    test_folder::make_repo(&root);
    let x = root.join("docs/x");
    fs::create_dir_all(x.join("sub")).unwrap();
    fs::create_dir_all(x.join("empty")).unwrap();
    fs::write(root.join(".gitignore"), "ignored.md\n").unwrap();
    for (file, text) in [
        ("a.md", "# A\n"),
        ("sub/b.md", "# B\n"),
        ("ignored.md", "# I\n"),
    ] {
        fs::write(x.join(file), text).unwrap();
    }
    fs::write(x.join(".hidden.md"), "# H\n").unwrap();
    fs::write(x.join("picture.bin"), [0u8, 159, 146, 150]).unwrap();
    fs::write(root.join("docs/keep.md"), "# K\n").unwrap();
    fs::write(root.join("outside.md"), "# O\n").unwrap();
    (root, x)
}

// FILES-127: the count names the files and the folders in the folder at any depth, and the files
// that the text view of the tree does not show: ignored, hidden or not text.
#[test]
fn a_count_names_the_files_the_folders_and_the_hidden_files() {
    let (root, x) = repo("folder-count");
    let counted = count(&root, &x).unwrap();
    assert_eq!(
        (counted.files, counted.folders, counted.hidden),
        (5, 2, 3),
        "{counted:?}"
    );
    let missing = count(&root, &root.join("docs/none"));
    assert!(missing.is_err_and(|why| why.starts_with("could not read none/")));
}

// FILES-127, FILES-132: the delete takes the folder with all that it holds; a link in it goes as
// a link, and its target and the files beside the folder stay.
#[test]
fn a_delete_takes_all_and_a_link_as_a_link() {
    let (root, x) = repo("folder-delete");
    symlink(root.join("outside.md"), x.join("sub/link.md")).unwrap();
    symlink(root.join("docs"), x.join("up")).unwrap();
    let counted = count(&root, &x).unwrap();
    assert_eq!(delete_all(&x, &counted), Ok(()));
    assert!(!x.exists(), "the folder is gone");
    assert_eq!(
        fs::read_to_string(root.join("outside.md")).unwrap(),
        "# O\n"
    );
    assert_eq!(
        fs::read_to_string(root.join("docs/keep.md")).unwrap(),
        "# K\n"
    );
}

// FILES-130: a folder that changed after its count keeps all that it holds.
#[test]
fn a_changed_folder_deletes_nothing() {
    let (root, x) = repo("folder-changed");
    let counted = count(&root, &x).unwrap();
    fs::write(x.join("sub/new.md"), "# N\n").unwrap();
    assert_eq!(delete_all(&x, &counted), Err(Refusal::Changed));
    for file in ["a.md", "sub/b.md", "sub/new.md", "picture.bin"] {
        assert!(x.join(file).is_file(), "{file} stays");
    }
}

// FILES-129: a file in the folder whose backup waits for the choice of the user keeps the folder
// as it is, and the refusal names the file.
#[test]
fn a_waiting_backup_deletes_nothing() {
    let (root, x) = repo("folder-backup");
    fs::write(x.join("a.md~~"), "# A before\n").unwrap();
    let counted = count(&root, &x).unwrap();
    let refused = delete_all(&x, &counted);
    assert!(
        matches!(&refused, Err(Refusal::Waits { path, .. }) if path.ends_with("docs/x/a.md")),
        "{refused:?}"
    );
    assert!(x.join("a.md").is_file() && x.join("a.md~~").is_file());
}

// FILES-131: a delete that stops on a failure keeps each file that it did not delete yet, and
// says how far it came.
#[test]
fn a_stopped_delete_keeps_the_rest_and_says_how_far() {
    // Setup: a folder with no write right that an interrupted run left gets it back, so that the
    // setup of `test_folder` removes it.
    let left = env::temp_dir().join(format!("folder-stopped-{:016x}", test_folder::tag()));
    let _ = fs::set_permissions(left.join("docs/x/sub"), fs::Permissions::from_mode(0o755));
    let (root, x) = repo("folder-stopped");
    let locked = x.join("sub");
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o555)).unwrap();
    let counted = count(&root, &x).unwrap();
    let refused = delete_all(&x, &counted);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    let Err(Refusal::Failed(why)) = refused else {
        panic!("a failure: {refused:?}");
    };
    // In path order `.hidden.md`, `a.md` and `ignored.md` go before `picture.bin`, and
    // `sub/b.md` stops the delete.
    assert!(
        why.starts_with("stopped after 4 of 5 files, 1 left in x/: "),
        "{why}"
    );
    assert!(x.join("sub/b.md").is_file(), "the rest stays");
    assert!(!x.join("a.md").exists());
}
