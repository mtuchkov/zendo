//! The count and the delete of a folder with all that it holds, on the disk.
use super::{count, count_on, delete_all, delete_on};
use crate::atomic;
use crate::core::app::Refusal;
use std::cell::Cell;
use std::io;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use std::{env, fs};
use zendo_test_support::test_folder;

/// zendo goes on: no panic stops its removals.
fn live() -> io::Result<()> {
    Ok(())
}

/// The folder of the lock files of zendo for the test repository `root` (WRITE-17).
fn locks(root: &Path) -> PathBuf {
    root.join(".zendo/locks")
}

/// The move of a folder to another name, as the runtime does it (`perform_files::set_aside`).
fn aside(from: &Path, to: &Path) -> io::Result<()> {
    fs::rename(from, to)
}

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
    let counted = count(&root, &x, true).unwrap();
    assert_eq!(
        (counted.files, counted.folders, counted.hidden),
        (5, 2, 3),
        "{counted:?}"
    );
    let missing = count(&root, &root.join("docs/none"), true);
    assert!(missing.is_err_and(|why| why.starts_with("could not read none/")));
}

// FILES-127, FILES-132: the delete takes the folder with all that it holds; a link in it goes as
// a link, and its target and the files beside the folder stay.
#[test]
fn a_delete_takes_all_and_a_link_as_a_link() {
    let (root, x) = repo("folder-delete");
    symlink(root.join("outside.md"), x.join("sub/link.md")).unwrap();
    symlink(root.join("docs"), x.join("up")).unwrap();
    let counted = count(&root, &x, true).unwrap();
    assert_eq!(
        delete_all(&x, &counted, (&locks(&root), &live, &aside), None),
        Ok(())
    );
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
    let counted = count(&root, &x, true).unwrap();
    fs::write(x.join("sub/new.md"), "# N\n").unwrap();
    assert_eq!(
        delete_all(&x, &counted, (&locks(&root), &live, &aside), None),
        Err(Refusal::Changed)
    );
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
    let counted = count(&root, &x, true).unwrap();
    let refused = delete_all(&x, &counted, (&locks(&root), &live, &aside), None);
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
    let counted = count(&root, &x, true).unwrap();
    let refused = delete_all(&x, &counted, (&locks(&root), &live, &aside), None);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();
    let Err(Refusal::Failed(why)) = refused else {
        panic!("a failure: {refused:?}");
    };
    // `sub/b.md` stops the delete; the files before it in the order of the disk are gone. The
    // refusal counts what is left on the disk.
    let numbers: Vec<usize> = why
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .collect();
    assert!(
        why.contains(" of 5 files, ") && why.contains(" left in x/: "),
        "{why}"
    );
    assert!(
        matches!(numbers[..], [done, 5, kept, ..] if done + kept == 5 && kept >= 1),
        "{why}"
    );
    assert!(x.join("sub/b.md").is_file(), "the rest stays");
}

// FILES-129, S73-9: a backup `name~~` whose `name` is gone still waits: the folder stays, and the
// refusal names its file.
#[test]
fn a_backup_with_no_file_deletes_nothing() {
    let (root, x) = repo("folder-orphan");
    fs::write(x.join("gone.md~~"), "# Only copy\n").unwrap();
    let counted = count(&root, &x, true).unwrap();
    let refused = delete_all(&x, &counted, (&locks(&root), &live, &aside), None);
    assert!(
        matches!(&refused, Err(Refusal::Waits { path, .. }) if path.ends_with("docs/x/gone.md")),
        "{refused:?}"
    );
    assert!(x.join("gone.md~~").is_file() && x.join("a.md").is_file());
}

// FILES-132: a folder path that is itself a link to a folder is not counted and not deleted: the
// files of its target stay.
#[test]
fn a_linked_folder_keeps_its_target() {
    let (root, x) = repo("folder-linked");
    let link = root.join("docs/link");
    symlink(&x, &link).unwrap();
    let counted = count(&root, &x, true).unwrap();
    let not = count(&root, &link, true);
    assert!(not.is_err_and(|why| why.contains("link/ is not a folder")));
    assert!(delete_all(&link, &counted, (&locks(&root), &live, &aside), None).is_err());
    assert!(x.join("a.md").is_file() && x.join("sub/b.md").is_file());
}

// FILES-130: a file whose text changed with the same size after the count keeps the folder.
#[test]
fn a_changed_text_of_the_same_size_deletes_nothing() {
    let (root, x) = repo("folder-same-size");
    let counted = count(&root, &x, true).unwrap();
    fs::write(x.join("a.md"), "# Z\n").unwrap();
    let later = SystemTime::now() + Duration::from_secs(3600);
    fs::File::options()
        .write(true)
        .open(x.join("a.md"))
        .and_then(|file| file.set_modified(later))
        .unwrap();
    assert_eq!(
        delete_all(&x, &counted, (&locks(&root), &live, &aside), None),
        Err(Refusal::Changed)
    );
    assert_eq!(fs::read_to_string(x.join("a.md")).unwrap(), "# Z\n");
}

// FAIL-9, FILES-131: once zendo ends by a panic, the delete starts no removal, and says that
// nothing went.
#[test]
fn a_delete_stops_when_zendo_ends() {
    let (root, x) = repo("folder-panic");
    let counted = count(&root, &x, true).unwrap();
    let alive = || Err(io::Error::other("zendo ends"));
    let refused = delete_all(&x, &counted, (&locks(&root), &alive, &aside), None);
    assert_eq!(
        refused,
        Err(Refusal::Failed(
            "stopped after 0 of 5 files, 5 left in x/: zendo ends".into()
        ))
    );
    assert!(x.join("a.md").is_file() && x.join("sub/b.md").is_file());
}

/// The disk of each path as the system tells it, but a folder named `mnt`, where another disk is
/// mounted.
fn mnt_mounted(path: &Path, meta: &fs::Metadata) -> u64 {
    meta.dev() + u64::from(path.file_name() == Some("mnt".as_ref()))
}

// FILES-134: another disk mounted on a folder in the folder of a delete: the count does not go
// into it, the delete takes nothing, and the refusal names it.
#[test]
fn a_mounted_disk_in_the_folder_deletes_nothing() {
    let (root, x) = repo("folder-mount");
    fs::create_dir_all(x.join("sub/mnt")).unwrap();
    fs::write(x.join("sub/mnt/disk.md"), "# D\n").unwrap();
    let why = "x/sub/mnt is another disk mounted in the folder";
    assert_eq!(
        count_on(&root, (&x, true), mnt_mounted),
        Err(why.to_string())
    );
    let counted = count(&root, &x, true).unwrap();
    let refused = delete_on(
        &x,
        &counted,
        ((&locks(&root), &live, &aside), None),
        mnt_mounted,
    );
    assert_eq!(refused, Err(Refusal::Failed(why.into())));
    assert!(x.join("sub/mnt/disk.md").is_file() && x.join("a.md").is_file());
}

// FILES-134: a folder that is itself the mount point of another disk is not counted and not
// deleted.
#[test]
fn a_folder_that_is_a_mounted_disk_deletes_nothing() {
    let (root, x) = repo("folder-mount-self");
    let mnt = root.join("docs/mnt");
    fs::rename(&x, &mnt).unwrap();
    let why = "mnt is another disk mounted in the folder";
    assert_eq!(
        count_on(&root, (&mnt, true), mnt_mounted),
        Err(why.to_string())
    );
    let counted = count(&root, &mnt, true).unwrap();
    let refused = delete_on(
        &mnt,
        &counted,
        ((&locks(&root), &live, &aside), None),
        mnt_mounted,
    );
    assert_eq!(refused, Err(Refusal::Failed(why.into())));
    assert!(mnt.join("a.md").is_file());
}

// FILES-127, FILES-25: a folder of the notes outside the repository, as the tree gives it with its
// whole path: the count names as hidden only the files that the notes of the tree do not show,
// and the delete takes the folder and leaves the notes beside it.
#[test]
fn a_notes_folder_outside_the_repository_counts_and_goes() {
    let (root, _) = repo("folder-notes");
    let notes = test_folder::temp("folder-notes-outside");
    let old = notes.join("old");
    fs::create_dir_all(&old).unwrap();
    for (file, text) in [
        ("a.md", "# A\n"),
        ("b.md", "# B\n"),
        (".hidden.md", "# H\n"),
    ] {
        fs::write(old.join(file), text).unwrap();
    }
    fs::write(old.join("picture.bin"), [0u8, 159]).unwrap();
    fs::write(notes.join("keep.md"), "# K\n").unwrap();
    let counted = count(&root, &old, true).unwrap();
    assert_eq!(
        (counted.files, counted.folders, counted.hidden),
        (4, 0, 2),
        "{counted:?}"
    );
    assert_eq!(
        delete_all(&old, &counted, (&locks(&root), &live, &aside), None),
        Ok(())
    );
    assert!(!old.exists() && notes.join("keep.md").is_file());
    let _ = fs::remove_dir_all(&notes);
}

// FILES-137, FILES-130: with a place in the trash, the folder goes there whole by a rename after
// the same checks: a changed folder goes nowhere.
#[test]
fn a_folder_goes_into_the_trash_whole() {
    use crate::core::shared::Trashed;
    let (root, x) = repo("folder-trash");
    let slot = root.join(".zendo/trash/1-1-2");
    let to = Trashed {
        item: slot.join("docs/x"),
        slot,
    };
    let locks = root.join(".zendo/locks");
    let into = |to: &Trashed| super::super::perform_files::into_trash(&locks, &x, to);
    let counted = count(&root, &x, true).unwrap();
    fs::write(x.join("late.md"), "# L\n").unwrap();
    let changed = delete_all(&x, &counted, (&locks, &live, &aside), Some((&to, &into)));
    assert_eq!(changed, Err(Refusal::Changed));
    assert!(x.join("late.md").is_file() && !to.slot.exists());
    let counted = count(&root, &x, true).unwrap();
    assert_eq!(
        delete_all(&x, &counted, (&locks, &live, &aside), Some((&to, &into))),
        Ok(())
    );
    assert!(!x.exists());
    assert_eq!(
        fs::read_to_string(to.item.join("sub/b.md")).unwrap(),
        "# B\n"
    );
}

// WRITE-17, FILES-129: while another zendo holds the lock of a file in the folder, its write runs:
// the delete waits for the lock, and while the lock stays, deletes nothing.
#[test]
fn a_file_whose_lock_another_zendo_holds_deletes_nothing() {
    let (root, x) = repo("folder-locked");
    let locks = locks(&root);
    let counted = count(&root, &x, true).unwrap();
    let held = atomic::lock(&locks, &x.join("a.md")).unwrap();
    let refused = delete_all(&x, &counted, (&locks, &live, &aside), None);
    drop(held);
    assert!(matches!(refused, Err(Refusal::Failed(_))), "{refused:?}");
    assert!(x.join("a.md").is_file() && x.join("sub/b.md").is_file());
}

// FILES-130: a file that another program replaced with a file of the same size and the same time
// of the last change keeps the folder: the replaced file is another file of the disk.
#[test]
fn a_file_replaced_with_the_same_size_and_time_deletes_nothing() {
    let (root, x) = repo("folder-same-time");
    let counted = count(&root, &x, true).unwrap();
    let file = x.join("a.md");
    let modified = fs::metadata(&file).and_then(|m| m.modified()).unwrap();
    let new = x.join("a.md.new");
    fs::write(&new, "# Z\n").unwrap();
    fs::File::options()
        .write(true)
        .open(&new)
        .and_then(|f| f.set_modified(modified))
        .unwrap();
    fs::rename(&new, &file).unwrap();
    let refused = delete_all(&x, &counted, (&locks(&root), &live, &aside), None);
    assert_eq!(refused, Err(Refusal::Changed));
    assert_eq!(fs::read_to_string(&file).unwrap(), "# Z\n");
}

// FILES-132, FILES-129: a link in the folder to a file outside it whose backup waits goes as a
// link: the backup of its target does not hold the delete, and the target and its backup stay.
#[test]
fn a_link_to_a_file_whose_backup_waits_goes_as_a_link() {
    let (root, x) = repo("folder-link-backup");
    symlink(root.join("outside.md"), x.join("link.md")).unwrap();
    fs::write(root.join("outside.md~~"), "# O before\n").unwrap();
    let counted = count(&root, &x, true).unwrap();
    let deleted = delete_all(&x, &counted, (&locks(&root), &live, &aside), None);
    assert_eq!(deleted, Ok(()));
    assert!(!x.exists(), "the folder is gone");
    assert!(root.join("outside.md").is_file() && root.join("outside.md~~").is_file());
}

// FILES-132: a folder in the folder that another program replaces with a link to a folder outside
// after the checks, right before the removals: the delete removes the link as a link and changes
// no file outside.
#[test]
fn a_folder_replaced_by_a_link_before_the_removals_keeps_the_files_outside() {
    let (root, x) = repo("folder-swap");
    let outside = root.join("elsewhere");
    fs::create_dir_all(outside.join("deeper")).unwrap();
    fs::write(outside.join("b.md"), "# Outside\n").unwrap();
    let counted = count(&root, &x, true).unwrap();
    let swapped = Cell::new(false);
    let alive = || {
        if !swapped.replace(true) {
            fs::rename(x.join("sub"), outside.join("deeper/sub"))?;
            symlink(&outside, x.join("sub"))?;
        }
        Ok(())
    };
    let _ = delete_all(&x, &counted, (&locks(&root), &alive, &aside), None);
    assert!(swapped.get(), "the folder was replaced");
    assert_eq!(
        fs::read_to_string(outside.join("b.md")).unwrap(),
        "# Outside\n"
    );
}

// FILES-129: a file of unsaved text whose name is outside the folder, but that is a link to a file
// in it, keeps the folder: the refusal names it.
#[test]
fn unsaved_text_through_a_link_into_the_folder_deletes_nothing() {
    use crate::core::app::FileOp;
    let (root, x) = repo("folder-alias");
    let alias = root.join("alias.md");
    symlink(x.join("a.md"), &alias).unwrap();
    let count = count(&root, &x, true).unwrap();
    let op = |unsaved| FileOp::DeleteAll {
        path: x.clone(),
        count,
        trash: None,
        unsaved,
    };
    let file_op = super::super::perform_files::file_op_when;
    let refused = file_op(Ok(()), &locks(&root), &op(vec![alias]));
    assert_eq!(
        refused,
        Err(Refusal::Failed(
            "unsaved text in alias.md: save it first".into()
        ))
    );
    assert!(x.join("a.md").is_file(), "the folder stays");
    let outside = vec![root.join("outside.md")];
    assert_eq!(file_op(Ok(()), &locks(&root), &op(outside)), Ok(None));
    assert!(
        !x.exists(),
        "a file of unsaved text outside the folder lets it go"
    );
}

// FILES-127, FILES-79: the count names as not shown the files that the view of the tree does not
// show: in a text view a markdown file too large to show, and in a view of markdown each file that
// is not markdown.
#[test]
fn a_count_follows_the_view_of_the_tree() {
    let (root, x) = repo("folder-count-view");
    fs::write(x.join("run.rs"), "fn main() {}\n").unwrap();
    fs::write(x.join("lib.rs"), "pub fn f() {}\n").unwrap();
    fs::write(x.join("big.md"), vec![b'a'; (2 << 20) + 1]).unwrap();
    let text = count(&root, &x, true).unwrap();
    assert_eq!((text.files, text.hidden), (8, 4), "{text:?}");
    let markdown = count(&root, &x, false).unwrap();
    assert_eq!((markdown.files, markdown.hidden), (8, 5), "{markdown:?}");
}

// FILES-127, WRITE-17: a folder of many files goes, with one open lock file at a time, and the
// check of the locks leaves no lock file of the deleted files behind.
#[test]
fn a_folder_of_many_files_goes_and_leaves_no_lock_files() {
    let (root, x) = repo("folder-many");
    let many = x.join("many");
    fs::create_dir_all(&many).unwrap();
    (0..1500).for_each(|n| fs::write(many.join(format!("{n}.md")), "# N\n").unwrap());
    let locks = locks(&root);
    let counted = count(&root, &x, true).unwrap();
    assert_eq!(counted.files, 1505);
    let deleted = delete_all(&x, &counted, (&locks, &live, &aside), None);
    assert_eq!(deleted, Ok(()));
    assert!(!x.exists(), "the folder is gone");
    let left = fs::read_dir(&locks).map_or(0, Iterator::count);
    assert_eq!(left, 0, "no lock file stays");
}

/// The names in the folder `dir`, sorted.
fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

// FILES-130, FILES-131: a file that another program makes in the folder after the checks, right
// before the removal, is not deleted: nothing goes, the question counts again, and no other name
// of the folder stays beside it.
#[test]
fn a_file_made_after_the_checks_keeps_the_folder() {
    let (root, x) = repo("folder-late");
    let counted = count(&root, &x, true).unwrap();
    let alive = || fs::write(x.join("late.md"), "# Late\n");
    let refused = delete_all(&x, &counted, (&locks(&root), &alive, &aside), None);
    assert_eq!(refused, Err(Refusal::Changed));
    assert_eq!(fs::read_to_string(x.join("late.md")).unwrap(), "# Late\n");
    assert!(x.join("a.md").is_file() && x.join("sub/b.md").is_file());
    assert_eq!(names_in(&root.join("docs")), ["keep.md", "x"]);
}

// FILES-132: a folder that another program replaces with a link after the checks is not deleted:
// the link stays, its target keeps its files, and the refusal says why.
#[test]
fn a_folder_replaced_by_a_link_after_the_checks_stays() {
    let (root, x) = repo("folder-link-late");
    let moved = root.join("docs/moved");
    let counted = count(&root, &x, true).unwrap();
    let alive = || fs::rename(&x, &moved).and_then(|()| symlink(&moved, &x));
    let refused = delete_all(&x, &counted, (&locks(&root), &alive, &aside), None);
    assert!(refused.is_err(), "{refused:?}");
    assert!(fs::symlink_metadata(&x).unwrap().file_type().is_symlink());
    assert!(moved.join("a.md").is_file() && moved.join("sub/b.md").is_file());
    assert_eq!(names_in(&root.join("docs")), ["keep.md", "moved", "x"]);
}

/// The move of a folder, which fails on the way back from its other name.
fn no_way_back(from: &Path, to: &Path) -> io::Result<()> {
    let away = from.to_string_lossy().contains(".zendo-delete-");
    if away {
        return Err(io::Error::other("the name is taken"));
    }
    fs::rename(from, to)
}

/// The write right back on each `sub` folder in `docs` of `root`, also under another name.
fn writable_again(root: &Path) {
    let docs = fs::read_dir(root.join("docs"))
        .into_iter()
        .flatten()
        .flatten();
    docs.for_each(|entry| {
        let _ = fs::set_permissions(entry.path().join("sub"), fs::Permissions::from_mode(0o755));
    });
}

// FILES-131, FAIL-6: a removal that stops, of a folder that cannot go back to its name: the
// refusal says how far it came and where the folder is now.
#[test]
fn a_stopped_removal_that_cannot_go_back_says_where_the_folder_is() {
    // Setup: a folder with no write right that an interrupted run left gets it back.
    writable_again(
        &env::temp_dir().join(format!("folder-no-way-back-{:016x}", test_folder::tag())),
    );
    let (root, x) = repo("folder-no-way-back");
    fs::set_permissions(x.join("sub"), fs::Permissions::from_mode(0o555)).unwrap();
    let counted = count(&root, &x, true).unwrap();
    let refused = delete_all(&x, &counted, (&locks(&root), &live, &no_way_back), None);
    writable_again(&root);
    let Err(Refusal::Failed(why)) = refused else {
        panic!("a failure: {refused:?}");
    };
    assert!(
        why.starts_with("stopped after ") && why.contains(" of 5 files, "),
        "{why}"
    );
    let away = root.join("docs/.x.zendo-delete-");
    let now = format!("x/ is now {}", away.display());
    assert!(why.contains(&now), "{why}");
    assert!(
        why.ends_with("and could not go back: the name is taken"),
        "{why}"
    );
}

// FILES-130, FAIL-6: a folder that changed after the checks and cannot go back to its name: the
// refusal says where it is now.
#[test]
fn a_changed_folder_that_cannot_go_back_says_where_it_is() {
    let (root, x) = repo("folder-changed-no-way-back");
    let counted = count(&root, &x, true).unwrap();
    let alive = || fs::write(x.join("late.md"), "# Late\n");
    let refused = delete_all(&x, &counted, (&locks(&root), &alive, &no_way_back), None);
    let Err(Refusal::Failed(why)) = refused else {
        panic!("a failure: {refused:?}");
    };
    let now = format!("x/ is now {}", root.join("docs/.x.zendo-delete-").display());
    assert!(why.starts_with(&now), "{why}");
    assert!(
        why.ends_with("and could not go back: the name is taken"),
        "{why}"
    );
}

// FAIL-6: a folder that cannot move aside before its delete stays, and the refusal names it and
// the name that it could not take.
#[test]
fn a_folder_that_cannot_move_aside_says_so() {
    let (root, x) = repo("folder-no-aside");
    let counted = count(&root, &x, true).unwrap();
    let busy = |_: &Path, _: &Path| Err(io::Error::other("busy"));
    let refused = delete_all(&x, &counted, (&locks(&root), &live, &busy), None);
    let Err(Refusal::Failed(why)) = refused else {
        panic!("a failure: {refused:?}");
    };
    assert!(
        why.starts_with("could not move x/ aside to .x.zendo-delete-"),
        "{why}"
    );
    assert!(why.ends_with(": busy"), "{why}");
    assert!(x.join("a.md").is_file());
}
