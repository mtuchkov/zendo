//! The copies of the bases of large documents on real files, each test in a folder of its own,
//! with the folders of its locks and of its copies beside it.
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::{fs, io, process};

use super::{clean, clean_process, folder, forget, keep, keep_with, read, start};
use crate::atomic::{Step, backup_of, disk, hold, lock, remove_lock};
use crate::core::shared::large_draft::{Copy, Draft, Saved};
use crate::core::shared::large_read::Scan;
use crate::runtime::docs::large_save::save;
use crate::runtime::docs::range_scan::scan;
use zendo_test_support::test_folder;

/// The file `big.md` with `text` in the folder of the test `name`, and the folder of the locks;
/// an earlier run of the test leaves nothing.
fn big_file(name: &str, text: &str) -> (PathBuf, PathBuf, PathBuf) {
    let top = test_folder::temp(&format!("zendo-large-base-{name}"));
    let _ = fs::remove_dir_all(&top);
    fs::create_dir_all(top.join("files")).unwrap();
    let path = top.join("files").join("big.md");
    fs::write(&path, text).unwrap();
    (top.join("files"), top.join("locks"), path)
}

/// A text of `lines` lines over several blocks of the index: "line 0", "line 1", ...
fn long_text(lines: usize) -> String {
    (0..lines).map(|n| format!("line {n}\n")).collect()
}

fn scanned(path: &Path) -> Scan {
    scan(path, None, &[]).unwrap().scan
}

/// The names of the files in `folder`; none when it is not there.
fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .map(|read| {
            read.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

/// The name of the copy `key` of this process.
fn copy_name(key: u64) -> String {
    format!("{}-{key}", process::id())
}

/// A draft over the scan of `path` with the line `line` replaced by `with`.
fn edited(path: &Path, line: usize, with: &str) -> Draft {
    let mut draft = Draft::new(&scanned(path));
    assert!(draft.edits_mut().replace(line..line + 1, vec![with.into()]));
    draft
}

// DOC-37 (issue #72): a copy holds the bytes of the base, and only them: a file that is not the
// base any more gives no copy, and nothing is written.
#[test]
fn a_copy_holds_the_base_and_only_the_base() {
    let text = long_text(50_000);
    let (_, locks, path) = big_file("holds", &text);
    let base = scanned(&path);
    let draft = Draft::new(&base);
    assert!(keep(&locks, &path, draft.base(), 4).unwrap());
    assert_eq!(read(&locks, 4, draft.base()).unwrap(), text.as_bytes());
    fs::write(&path, text.replace("line 9\n", "LINE 9\n")).unwrap();
    assert!(
        !keep(&locks, &path, draft.base(), 5).unwrap(),
        "not the base"
    );
    assert_eq!(names(&folder(&locks)), [copy_name(4)]);
    let other = Draft::new(&scanned(&path));
    assert!(
        read(&locks, 4, other.base()).is_none(),
        "a copy of another base"
    );
}

// DOC-37 (issue #72): a save that writes the file puts the same bytes into the next copy; the copy
// before it stays until the core removes it, as the keys typed during a merge still need it.
#[test]
fn a_save_renews_the_copy_with_the_bytes_that_it_wrote() {
    let (_, locks, path) = big_file("renews", &long_text(50_000));
    let draft = edited(&path, 1, "mine");
    assert!(keep(&locks, &path, draft.base(), 0).unwrap());
    let copy = Some(Copy { held: 0, next: 1 });
    let Saved::Written(written) = save(&locks, &path, &draft, copy).unwrap() else {
        panic!("written")
    };
    assert!(written.copied);
    assert_eq!(
        fs::read(folder(&locks).join(copy_name(1))).unwrap(),
        fs::read(&path).unwrap()
    );
    let mut both = vec![copy_name(0), copy_name(1)];
    both.sort();
    assert_eq!(
        names(&folder(&locks)),
        both,
        "the core removes the old copy"
    );
}

// DOC-38, WRITE-12, WRITE-19 (issue #72): with a copy of the base, a change from outside that meets
// no edited line merges with the edits, and the user sees no question; a change of the edited line
// keeps the version from outside in the file, and the text of zendo in `name~~`.
#[test]
fn a_change_from_outside_merges_or_asks() {
    let text = long_text(50_000);
    let (folder_of_files, locks, path) = big_file("merges", &text);
    let draft = edited(&path, 1, "mine");
    assert!(keep(&locks, &path, draft.base(), 0).unwrap());
    let theirs = text.replace("\nline 40000\n", "\ntheirs\n");
    fs::write(&path, &theirs).unwrap();
    let Saved::Merged(written) =
        save(&locks, &path, &draft, Some(Copy { held: 0, next: 1 })).unwrap()
    else {
        panic!("merged")
    };
    let merged = theirs.replace("\nline 1\n", "\nmine\n");
    assert_eq!(fs::read_to_string(&path).unwrap(), merged, "both changes");
    assert!(written.copied && written.len == merged.len() as u64);
    assert_eq!(names(&folder_of_files), ["big.md"], "no question");
    let draft = edited(&path, 1, "mine again");
    assert!(
        read(&locks, 1, draft.base()).is_some(),
        "the copy of the merge"
    );
    let theirs = merged.replace("\nmine\n", "\ntheirs too\n");
    fs::write(&path, &theirs).unwrap();
    let saved = save(&locks, &path, &draft, Some(Copy { held: 1, next: 0 })).unwrap();
    assert!(matches!(saved, Saved::Kept(_)), "{saved:?}");
    assert_eq!(
        fs::read_to_string(&path).unwrap(),
        theirs,
        "the version from outside"
    );
    assert_eq!(
        fs::read_to_string(backup_of(&path)).unwrap(),
        merged.replace("\nmine\n", "\nmine again\n"),
        "name~~ holds the text of zendo"
    );
}

/// The steps of a write that stop halfway through the copy, as a full disk does.
fn stops_halfway(step: Step) -> io::Result<()> {
    match step {
        Step::Put(path, content) => {
            disk(Step::Put(path, &content[..content.len() / 2]))?;
            Err(io::Error::other("No space left on device"))
        }
        step => disk(step),
    }
}

// DOC-40, FAIL-2 (issue #72): a copy that stops halfway leaves no part of it, and gives the error.
#[test]
fn a_copy_stopped_halfway_leaves_no_part() {
    let (_, locks, path) = big_file("halfway", &long_text(50_000));
    let draft = Draft::new(&scanned(&path));
    let error = keep_with(&locks, &path, draft.base(), 2, &stops_halfway).unwrap_err();
    assert!(error.to_string().contains("No space left"), "{error}");
    assert!(names(&folder(&locks)).is_empty(), "no part of the copy");
}

// DOC-41 (issue #72): the start removes each copy of a zendo that no running zendo holds, the
// copies that a crash left; the copies of a running zendo stay, and so do the copies of this one.
#[test]
fn the_start_removes_copies_that_a_crash_left() {
    let (_, locks, _) = big_file("crash", "");
    let bases = folder(&locks);
    fs::create_dir_all(&bases).unwrap();
    let running = hold(&locks, &bases.join("4000000001")).unwrap().unwrap();
    for name in ["4000000001-3", "4000000002-7", "4000000002-8"] {
        fs::write(bases.join(name), "old").unwrap();
    }
    let (mine, words) = start(&locks);
    assert_eq!(words, None, "nothing to tell");
    let mine = mine.expect("this zendo holds its lock");
    let marker = process::id().to_string();
    let sorted = |mut names: Vec<String>| {
        names.sort();
        names
    };
    assert_eq!(
        names(&bases),
        sorted(vec!["4000000001-3".into(), marker.clone()])
    );
    fs::write(bases.join(copy_name(1)), "mine").unwrap();
    clean(&locks).unwrap();
    let all = vec!["4000000001-3".into(), marker.clone(), copy_name(1)];
    assert_eq!(names(&bases), sorted(all));
    drop((running, mine));
    clean(&locks).unwrap();
    assert!(names(&bases).is_empty(), "no zendo holds them now");
}

// DOC-42, FAIL-3 (issue #72): no copy goes into a folder of the user: the folder of the file holds
// only the file after a copy and a save, and the folder of the copies opens to its user only.
#[test]
fn no_copy_goes_into_a_folder_of_the_user() {
    let (folder_of_files, locks, path) = big_file("user", &long_text(50_000));
    let draft = edited(&path, 3, "mine");
    assert!(keep(&locks, &path, draft.base(), 0).unwrap());
    assert!(matches!(
        save(&locks, &path, &draft, Some(Copy { held: 0, next: 1 })).unwrap(),
        Saved::Written(_)
    ));
    assert_eq!(names(&folder_of_files), ["big.md"]);
    let mode = fs::metadata(folder(&locks)).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700, "{mode:o}");
    assert!(!folder(&locks).starts_with(&folder_of_files));
}

// DOC-41 (issue #72): this zendo takes the lock of its process before the cleanup, also when the
// cleanup cannot remove a left copy; the cleanup removes the others, and the lock files of what it
// removes, so that the folder of the locks does not grow with each start or each copy.
#[test]
fn a_start_holds_its_lock_and_leaves_no_lock_file_behind() {
    let (_, locks, path) = big_file("lock-files", &long_text(50_000));
    let bases = folder(&locks);
    fs::create_dir_all(bases.join("4000000003-9").join("inside")).unwrap();
    for name in ["4000000003", "4000000003-2", "4000000004-1"] {
        drop(lock(&locks, &bases.join(name)).unwrap());
        fs::write(bases.join(name), "old").unwrap();
    }
    let (mine, words) = start(&locks);
    let words = words.expect("a copy that cannot go is told");
    assert!(
        words.contains("could not remove") && words.contains(&bases.display().to_string()),
        "{words}"
    );
    assert!(
        mine.is_some(),
        "the lock of this zendo is held all the same"
    );
    let mut left = vec!["4000000003-9".to_string(), process::id().to_string()];
    left.sort();
    assert_eq!(names(&bases), left);
    assert_eq!(
        names(&locks).len(),
        1,
        "only the lock of this zendo: {:?}",
        names(&locks)
    );
    let draft = Draft::new(&scanned(&path));
    assert!(keep(&locks, &path, draft.base(), 6).unwrap());
    let with_copy = names(&locks).len();
    forget(&locks, 6).unwrap();
    assert_eq!(
        names(&locks).len(),
        with_copy - 1,
        "a removed copy leaves no lock file"
    );
}

// DOC-38, WRITE-12 (issue #72): keys typed during a save that merged, on a line that the save
// changed, merge again over the text that the save sent: only the keys meet the change from
// outside, so the file gets them with no question.
#[test]
fn keys_on_the_line_of_a_merged_save_merge_again() {
    let text = long_text(50_000);
    let (folder_of_files, locks, path) = big_file("merge-again", &text);
    let sent = edited(&path, 1, "mine");
    assert!(keep(&locks, &path, sent.base(), 0).unwrap());
    fs::write(&path, text.replace("\nline 40000\n", "\ntheirs\n")).unwrap();
    let copy = Some(Copy { held: 0, next: 1 });
    assert!(matches!(
        save(&locks, &path, &sent, copy).unwrap(),
        Saved::Merged(_)
    ));
    let mut draft = sent.clone();
    assert!(
        draft
            .edits_mut()
            .replace(1..2, vec!["mine and more".into()])
    );
    draft.set_merged(Some(sent.edits().clone()));
    let saved = save(&locks, &path, &draft, copy).unwrap();
    assert!(matches!(saved, Saved::Merged(_)), "{saved:?}");
    let both = text
        .replace("\nline 40000\n", "\ntheirs\n")
        .replace("\nline 1\n", "\nmine and more\n");
    assert_eq!(fs::read_to_string(&path).unwrap(), both);
    assert_eq!(names(&folder_of_files), ["big.md"], "no question");
}

// DOC-40 (issue #72): a save that wrote the file but could not renew the copy of the base tells the
// failure, with no copy of the new base, and the file holds the edits.
#[test]
fn a_failed_renewal_is_told() {
    let (_, locks, path) = big_file("renewal", &long_text(50_000));
    let draft = edited(&path, 1, "mine");
    assert!(keep(&locks, &path, draft.base(), 0).unwrap());
    fs::create_dir_all(folder(&locks).join(copy_name(1)).join("inside")).unwrap();
    let Saved::Written(written) =
        save(&locks, &path, &draft, Some(Copy { held: 0, next: 1 })).unwrap()
    else {
        panic!("written")
    };
    assert!(
        !written.copied && written.copy_failed.is_some(),
        "{written:?}"
    );
    assert!(fs::read_to_string(&path).unwrap().contains("\nmine\n"));
}

// DOC-41 (issue #72): a cleanup whose lock went stale, as another cleanup removed the lock file of
// the mark between the open and the lock, removes nothing: the next start cleans the names.
#[test]
fn a_cleanup_on_a_removed_lock_file_removes_nothing() {
    let (_, locks, _) = big_file("stale-lock", "");
    let bases = folder(&locks);
    fs::create_dir_all(&bases).unwrap();
    fs::write(bases.join("4000000005-1"), "old").unwrap();
    let left = vec!["4000000005-1".to_string()];
    let removed = |mark: &Path| remove_lock(&locks, mark).unwrap();
    clean_process(&locks, &bases, ("4000000005", &left), &removed).unwrap();
    assert_eq!(names(&bases), left, "the stale lock keeps no zendo out");
    clean(&locks).unwrap();
    assert!(names(&bases).is_empty(), "the next start cleans them");
}
