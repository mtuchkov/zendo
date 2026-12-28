//! The folders of deletes that did not finish, on the disk.
use super::{found, runs_as_zendo};
use crate::core::shared::library_io::{Left, LeftDelete, News};
use crate::runtime::docs::perform_files::put_back_left;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use zendo_test_support::test_folder;

/// A number of a process that no process has: above the largest one of Linux and of macOS.
const ENDED: u32 = 2_000_000_000;

/// The folders of deletes that did not finish that the runtime finds under `root`.
fn left_under(root: &Path) -> Vec<LeftDelete> {
    match found(&[root.to_path_buf()]) {
        News::Left(Left::Found(left)) => left,
        news => panic!("the folders of deletes: {news:?}"),
    }
}

/// The folder `docs/.<name>.zendo-delete-<pid>-0` of the repository `root`, with a file in it.
fn aside(root: &Path, name: &str, pid: u32) -> PathBuf {
    let aside = root.join(format!("docs/.{name}.zendo-delete-{pid}-0"));
    fs::create_dir_all(aside.join("sub")).unwrap();
    fs::write(aside.join("sub/a.md"), "# A\n").unwrap();
    aside
}

// FILES-151: the runtime finds a folder of a delete that did not finish at any depth, with whether
// a process of its number runs and whether its name is free; it does not go into it, and a name
// that only looks like one is no such folder.
#[test]
fn the_folders_of_deletes_that_did_not_finish_are_found() {
    let root = test_folder::temp("left-found");
    test_folder::make_repo(&root);
    let free = aside(&root, "free", ENDED);
    let taken = aside(&root, "taken", ENDED);
    fs::create_dir_all(root.join("docs/taken")).unwrap();
    let running = aside(&root, "running", process::id());
    fs::create_dir_all(root.join("docs/.no.zendo-delete-x-0")).unwrap();
    fs::create_dir_all(free.join(".inner.zendo-delete-1-0")).unwrap();
    let mut left = left_under(&root);
    left.sort_by(|a, b| a.aside.cmp(&b.aside));
    let docs = root.join("docs");
    let at = |aside: &Path, name: &str, (running, free)| LeftDelete {
        aside: aside.to_path_buf(),
        path: docs.join(name),
        running,
        free,
    };
    assert_eq!(
        left,
        [
            at(&free, "free", (false, true)),
            at(&running, "running", (true, true)),
            at(&taken, "taken", (false, false)),
        ]
    );
}

// FILES-151: a folder of a delete that did not finish goes back to its free name with all that it
// holds; while the name is taken, it stays where it is and the answer says why.
#[test]
fn a_left_folder_goes_back_only_to_a_free_name() {
    let root = test_folder::temp("left-back");
    test_folder::make_repo(&root);
    let away = aside(&root, "x", ENDED);
    let path = root.join("docs/x");
    fs::create_dir_all(&path).unwrap();
    let taken = put_back_left(away.clone(), path.clone());
    let refused = Left::Back {
        aside: away.clone(),
        path: path.clone(),
        result: Err("x is taken".into()),
    };
    assert!(matches!(taken, News::Left(left) if left == refused));
    assert!(away.join("sub/a.md").is_file(), "it stays");
    fs::remove_dir(&path).unwrap();
    let went = put_back_left(away.clone(), path.clone());
    assert!(matches!(
        went,
        News::Left(Left::Back { result: Ok(true), .. })
    ));
    assert_eq!(fs::read_to_string(path.join("sub/a.md")).unwrap(), "# A\n");
    assert!(!away.exists());
}

// FILES-151: a process of the number whose program is not zendo does not run the delete: its
// number was taken again after the crash.
#[test]
fn another_program_with_the_number_is_no_running_zendo() {
    assert!(!runs_as_zendo(Some(true), || Some("bash".into())));
    assert!(runs_as_zendo(Some(true), || Some("zendo".into())));
    assert!(
        runs_as_zendo(Some(true), || None),
        "a name that zendo cannot read"
    );
    assert!(!runs_as_zendo(Some(false), || Some("zendo".into())));
}

// FILES-151: a process of another user, whom zendo may not signal (EPERM), counts as running: it
// may be a zendo that still deletes the folder.
#[test]
fn a_process_of_another_user_counts_as_running() {
    assert!(runs_as_zendo(None, || None));
}

// FILES-151: a folder that is gone when its move back runs, as another zendo moved it back, moves
// nothing, and the answer says that its name is there.
#[test]
fn a_left_folder_that_is_gone_moves_nothing() {
    let root = test_folder::temp("left-back-gone");
    test_folder::make_repo(&root);
    let away = aside(&root, "x", ENDED);
    let path = root.join("docs/x");
    fs::rename(&away, &path).unwrap();
    let went = put_back_left(away.clone(), path.clone());
    assert!(matches!(went, News::Left(Left::Back { result: Ok(true), .. })));
    let gone = put_back_left(away, root.join("docs/y"));
    assert!(matches!(gone, News::Left(Left::Back { result: Ok(false), .. })));
    assert!(path.join("sub/a.md").is_file());
}
