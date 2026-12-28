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

/// A repository of the test `name`.
fn repo(name: &str) -> PathBuf {
    let root = test_folder::temp(name);
    test_folder::make_repo(&root);
    root
}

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

/// The facts of the folder `aside` of `docs/<name>` of `root`.
fn fact(root: &Path, (aside, name): (&Path, &str), (running, free): (bool, bool)) -> LeftDelete {
    LeftDelete {
        aside: aside.to_path_buf(),
        path: root.join("docs").join(name),
        running,
        free,
    }
}

// FILES-151: a folder of a delete that did not finish, of a process that ended and with a free
// name, is found at any depth; the walk does not go into it, and a name that only looks like one
// is no such folder.
#[test]
fn a_folder_of_an_ended_delete_with_a_free_name_is_found() {
    let root = repo("left-found-free");
    let free = aside(&root, "free", ENDED);
    fs::create_dir_all(free.join(".inner.zendo-delete-1-0")).unwrap();
    fs::create_dir_all(root.join("docs/.no.zendo-delete-x-0")).unwrap();
    let want = fact(&root, (&free, "free"), (false, true));
    assert_eq!(left_under(&root), [want]);
}

// FILES-151: a folder whose name is taken is found with its name not free.
#[test]
fn a_folder_with_a_taken_name_is_found() {
    let root = repo("left-found-taken");
    let taken = aside(&root, "taken", ENDED);
    fs::create_dir_all(root.join("docs/taken")).unwrap();
    let want = fact(&root, (&taken, "taken"), (false, false));
    assert_eq!(left_under(&root), [want]);
}

// FILES-151: a folder of a zendo that runs, here the process of the test, is found as running.
#[test]
fn a_folder_of_a_running_zendo_is_found_as_running() {
    let root = repo("left-found-running");
    let running = aside(&root, "running", process::id());
    let want = fact(&root, (&running, "running"), (true, true));
    assert_eq!(left_under(&root), [want]);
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

// FILES-151: a folder goes back to its free name with all that it holds.
#[test]
fn a_left_folder_goes_back_to_a_free_name() {
    let root = repo("left-back-free");
    let away = aside(&root, "x", ENDED);
    let path = root.join("docs/x");
    let went = put_back_left(away.clone(), path.clone());
    assert!(matches!(
        went,
        News::Left(Left::Back {
            result: Ok(true),
            ..
        })
    ));
    assert_eq!(fs::read_to_string(path.join("sub/a.md")).unwrap(), "# A\n");
    assert!(!away.exists());
}

// FILES-151: while the name is taken, the folder stays where it is and the answer says why.
#[test]
fn a_left_folder_stays_while_its_name_is_taken() {
    let root = repo("left-back-taken");
    let away = aside(&root, "x", ENDED);
    let path = root.join("docs/x");
    fs::create_dir_all(&path).unwrap();
    let refused = Left::Back {
        aside: away.clone(),
        path: path.clone(),
        result: Err("x is taken".into()),
    };
    let taken = put_back_left(away.clone(), path);
    assert!(matches!(taken, News::Left(left) if left == refused));
    assert!(away.join("sub/a.md").is_file(), "it stays");
}

// FILES-151: a folder that is gone when its move back runs, as another zendo moved it back, moves
// nothing, and the answer says that its name is there.
#[test]
fn a_left_folder_that_is_gone_moves_nothing() {
    let root = repo("left-back-gone");
    let away = aside(&root, "x", ENDED);
    let path = root.join("docs/x");
    fs::rename(&away, &path).unwrap();
    let went = put_back_left(away.clone(), path.clone());
    assert!(matches!(
        went,
        News::Left(Left::Back {
            result: Ok(true),
            ..
        })
    ));
    let gone = put_back_left(away, root.join("docs/y"));
    assert!(matches!(
        gone,
        News::Left(Left::Back {
            result: Ok(false),
            ..
        })
    ));
    assert!(path.join("sub/a.md").is_file());
}
