//! The pull lands in the notes through zendo, each test with its repos and its lock files in a
//! folder of its own.
use super::{Duration, Landed, OsStr, OsString, Path, batch, changes, diff, land};
use crate::atomic;
use crate::setup::sync::git::State;
use crate::setup::sync::git::pull_push_in;
use crate::setup::sync::stage::commit_in;
use crate::setup::sync::syncer::Syncer;
use crate::setup::sync::syncer::Worker;
use crate::setup::sync::{git, mirror};
use std::cell::RefCell;
use std::collections::HashSet;
#[cfg(not(target_os = "macos"))]
use std::ffi;
use std::os::unix::fs as unix_fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::{fs as std_fs, process};
use zendo_test_support::test_folder;
use zendo_test_support::testing;
use zendo_test_support::testing::waits;

/// The limit of a git of a test that ends: far above its time, also on a loaded machine.
const T: Duration = waits::WITHIN;

/// A bare remote and two clones `a` and `b` with a first commit of `a/~/x.md` and `a/~/gone.md`,
/// and the folder of the lock files of the test `name`; an earlier run leaves nothing. The config
/// of each clone names the author and signs nothing, whatever the config of the user says.
fn two_clones(name: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let base = test_folder::temp(&format!("zendo-sync-land-{name}"));
    let _ = std_fs::remove_dir_all(&base);
    std_fs::create_dir_all(&base).unwrap();
    git(
        &base,
        &["init", "-q", "--bare", "-b", "main", "remote.git"],
        T,
    )
    .unwrap();
    let (a, b, locks) = (base.join("a"), base.join("b"), base.join("locks"));
    for clone in [&a, &b] {
        git(
            &base,
            &["clone", "-q", "remote.git", &clone.to_string_lossy()],
            T,
        )
        .unwrap();
        for (key, value) in [
            ("user.email", "t@example.com"),
            ("user.name", "t"),
            ("commit.gpgsign", "false"),
        ] {
            git(clone, &["config", key, value], T).unwrap();
        }
        git(clone, &["checkout", "-q", "-B", "main"], T).unwrap();
    }
    std_fs::create_dir_all(a.join("a/~")).unwrap();
    std_fs::write(a.join("a/~/x.md"), "# x\n").unwrap();
    std_fs::write(a.join("a/~/gone.md"), "# gone\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    (base, a, b, locks)
}

/// `b` changes `x.md` of the folder of `a` (as a consolidate of another machine does), deletes
/// `gone.md`, adds a note in a new folder, and pushes.
fn b_changes_the_notes(b: &Path, locks: &Path) {
    std_fs::write(b.join("a/~/x.md"), "# x from b\n").unwrap();
    std_fs::remove_file(b.join("a/~/gone.md")).unwrap();
    std_fs::create_dir_all(b.join("b/new")).unwrap();
    std_fs::write(b.join("b/new/y.md"), "# y\n").unwrap();
    assert_eq!(commit_in(b, b, "notes of b", locks), Ok(true));
    assert_eq!(pull_push_in(b, locks), State::Synced);
}

fn read(path: &Path) -> String {
    std_fs::read_to_string(path).unwrap_or_else(|e| format!("({e})"))
}

// NOTESREP-2, WRITE-8, WRITE-17: what a pull brings lands in the notes: a changed note in place
// (it keeps its identity), a new note in a new folder, and a deleted note with its empty folder.
#[test]
fn a_pull_lands_in_the_notes() {
    let (base, a, b, locks) = two_clones("lands");
    let inode = std_fs::metadata(a.join("a/~/x.md")).unwrap().ino();
    b_changes_the_notes(&b, &locks);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(read(&a.join("a/~/x.md")), "# x from b\n");
    assert_eq!(
        std_fs::metadata(a.join("a/~/x.md")).unwrap().ino(),
        inode,
        "the note keeps its identity"
    );
    assert!(!a.join("a/~/gone.md").exists());
    assert_eq!(read(&a.join("b/new/y.md")), "# y\n");
    assert_eq!(
        commit_in(&a, &a.join("a"), "notes", &locks),
        Ok(false),
        "the landed notes are no change"
    );
    let _ = std_fs::remove_dir_all(&base);
}

/// The output of each git command of the conflict `state`, run by a shell as the user pastes it.
fn told_steps(state: &State) -> Vec<Vec<u8>> {
    let State::Conflict(told) = state else {
        panic!("no conflict: {state:?}")
    };
    let steps: Vec<&str> = told
        .split('`')
        .filter(|part| part.starts_with("git "))
        .collect();
    assert!(!steps.is_empty(), "a command in {told}");
    let run = |step: &&str| {
        let out = process::Command::new("sh")
            .args(["-c", step])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{step}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.stdout
    };
    steps.iter().map(run).collect()
}

/// The first step of the conflict `state`: the text of the other machine of its first note.
fn told_step(state: &State) -> String {
    String::from_utf8_lossy(&told_steps(state)[0]).into_owned()
}

// NOTESREP-3 (B4B-102): a pull brings another text of a note that changed here since the last
// commit. The sync stops with a conflict that names the note: no commit and no push, and the note
// keeps the text of this machine. When the note holds the text of the other machine, which the
// message shows, the sync goes on, and the edit of this machine goes on top of it.
#[test]
fn a_note_changed_here_and_there_stops_the_sync() {
    let (base, a, b, locks) = two_clones("here");
    b_changes_the_notes(&b, &locks);
    let x = a.join("a/~/x.md");
    std_fs::write(&x, "# x from a\n").unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(
        matches!(pulled, State::Conflict(ref e) if e.contains("a/~/x.md")),
        "{pulled:?}"
    );
    assert!(pulled.label().is_some_and(|l| l.contains("a/~/x.md")));
    let mut w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.set(pulled);
    let head = git(&a, &["rev-parse", "HEAD"], T).unwrap();
    std_fs::write(a.join("a/~/other.md"), "# other\n").unwrap();
    w.step();
    assert!(matches!(w.state(), State::Conflict(_)), "{:?}", w.state());
    assert_eq!(read(&x), "# x from a\n");
    assert_eq!(
        git(&a, &["rev-parse", "HEAD"], T).unwrap(),
        head,
        "no commit while the sync stops"
    );
    assert_eq!(
        git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(),
        "# x from b"
    );
    std_fs::write(&x, told_step(&w.state())).unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    std_fs::write(&x, "# x from a and b\n").unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(
        git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(),
        "# x from a and b"
    );
    assert_eq!(
        git(&base.join("remote.git"), &["show", "main:a/~/other.md"], T).unwrap(),
        "# other"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-6 (B4B-101, B4B-102): this machine committed its text of a note whose name has a
// space and a quote, and the other machine changed it too. The step of the message works in a
// shell, and a note with the text of the other machine ends the conflict with no commit: the
// merge takes that text.
#[test]
fn a_committed_conflict_ends_when_the_note_holds_the_other_text() {
    let (base, a, b, locks) = two_clones("committed-both");
    let name = "a/~/it's my note.md";
    std_fs::write(a.join(name), "# mine\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "a", &locks), Ok(true));
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    std_fs::write(b.join(name), "# from b\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    std_fs::write(a.join(name), "# from a\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "a", &locks), Ok(true));
    let mut w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert!(
        matches!(w.state(), State::Conflict(ref e) if e.contains("it's my note.md")),
        "{:?}",
        w.state()
    );
    std_fs::write(a.join(name), told_step(&w.state())).unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(
        git(
            &base.join("remote.git"),
            &["show", &format!("main:{name}")],
            T
        )
        .unwrap(),
        "# from b"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-6 (B4B-101): the other machine deleted a note that this machine edited. The
// message says so, and a delete here ends the conflict.
#[test]
fn a_note_deleted_there_and_edited_here_ends_with_a_delete() {
    let (base, a, b, locks) = two_clones("deleted-there");
    b_changes_the_notes(&b, &locks);
    let gone = a.join("a/~/gone.md");
    std_fs::write(&gone, "# gone, edited here\n").unwrap();
    let mut w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert!(
        matches!(w.state(), State::Conflict(ref e) if e.contains("a/~/gone.md: the other machine deleted it")),
        "{:?}",
        w.state()
    );
    std_fs::remove_file(&gone).unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert!(git(&base.join("remote.git"), &["show", "main:a/~/gone.md"], T).is_err());
    let _ = std_fs::remove_dir_all(&base);
}

// WRITE-17, NOTESREP-3 (B4B-32, B4B-50): a write of zendo holds a note of a pull. No note of the
// pull lands and the branch waits, so `git status` shows nothing that nobody made; a later edit of
// the other machine then lands with the rest at the next interval, with no conflict.
#[test]
fn a_note_that_a_write_holds_lands_at_the_next_interval() {
    let (base, a, b, locks) = two_clones("held");
    b_changes_the_notes(&b, &locks);
    let x = a.join("a/~/x.md");
    let held = atomic::lock(&locks, &x).unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(
        pulled.label().is_none(),
        "a note that a write holds is no problem: {pulled:?}"
    );
    assert_eq!(read(&x), "# x\n");
    assert!(
        !a.join("b/new/y.md").exists() && a.join("a/~/gone.md").exists(),
        "no note of the pull lands"
    );
    assert_eq!(
        git(&a, &["status", "--porcelain"], T).unwrap(),
        "",
        "no change that nobody made"
    );
    std_fs::write(b.join("b/new/y.md"), "# y again\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b again", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    drop(held);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(read(&x), "# x from b\n");
    assert_eq!(read(&a.join("b/new/y.md")), "# y again\n");
    assert!(!a.join("a/~/gone.md").exists());
    let _ = std_fs::remove_dir_all(&base);
}

// FAIL-1, NOTESREP-2: when the notes cannot get what a pull brought, the sync shows the failure,
// the branch does not move, and the next pull lands it: no commit takes the old note back.
#[test]
fn what_a_pull_brought_lands_after_a_failure() {
    let (base, a, b, locks) = two_clones("retry");
    b_changes_the_notes(&b, &locks);
    let broken = base.join("not-a-folder");
    std_fs::write(&broken, "").unwrap();
    assert!(matches!(pull_push_in(&a, &broken), State::Failed(ref e) if e.contains("lock folder")));
    assert_eq!(read(&a.join("a/~/x.md")), "# x\n");
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(false));
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(read(&a.join("a/~/x.md")), "# x from b\n");
    assert_eq!(
        git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(),
        "# x from b"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-30): the user moves the branch back with `git reset HEAD~1`. The sync
// takes the notes as they are: the typed text stays, and the next commit has it.
#[test]
fn a_reset_of_the_user_lands_nothing() {
    let (base, a, _, locks) = two_clones("reset");
    let x = a.join("a/~/x.md");
    std_fs::write(&x, "# x v2 typed\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
    git(&a, &["reset", "-q", "HEAD~1"], T).unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
    assert_eq!(read(&x), "# x v2 typed\n");
    assert_eq!(
        git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(),
        "# x v2 typed"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-31): the user commits by hand, and then zendo saves a committed note:
// no conflict, and the save goes into the next commit.
#[test]
fn a_commit_of_the_user_and_a_save_are_no_conflict() {
    let (base, a, _, locks) = two_clones("by-hand");
    let x = a.join("a/~/x.md");
    std_fs::write(&x, "# x v2\n").unwrap();
    git(&a, &["commit", "-q", "-a", "-m", "by hand"], T).unwrap();
    atomic::in_place(&locks, &x, "# x v3 saved\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(
        git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(),
        "# x v3 saved"
    );
    let _ = std_fs::remove_dir_all(&base);
}

/// `b` pushes `x.md` "# x from b"; `a` commits "# x from a" and starts a rebase onto it in the
/// work tree `tree` that stops on the conflict.
fn rebase_halfway(a: &Path, b: &Path, locks: &Path, tree: &Path) {
    std_fs::write(b.join("a/~/x.md"), "# x from b\n").unwrap();
    assert_eq!(commit_in(b, &b.join("a"), "b", locks), Ok(true));
    assert_eq!(pull_push_in(b, locks), State::Synced);
    std_fs::write(a.join("a/~/x.md"), "# x from a\n").unwrap();
    assert_eq!(commit_in(a, &a.join("a"), "a", locks), Ok(true));
    git(a, &["fetch", "-q", "origin"], T).unwrap();
    let work_tree = format!("--work-tree={}", tree.display());
    assert!(git(a, &[&work_tree, "rebase", "origin/main"], T).is_err());
    assert!(a.join(".git/rebase-merge").exists());
}

// NOTESREP-3, FAIL-1 (B4B-30): while a rebase of the user stops halfway, the sync commits nothing
// and says why; the notes stay as they are.
#[test]
fn a_rebase_of_the_user_halfway_stops_the_commit() {
    let (base, a, b, locks) = two_clones("user-rebase");
    rebase_halfway(&a, &b, &locks, &a);
    let y = a.join("a/~/y.md");
    std_fs::write(&y, "# y typed\n").unwrap();
    let made = commit_in(&a, &a.join("a"), "notes", &locks);
    assert!(
        matches!(made, Err(ref e) if e.contains("rebase")),
        "{made:?}"
    );
    assert_eq!(read(&y), "# y typed\n");
    assert!(
        a.join(".git/rebase-merge").exists(),
        "the rebase of the user stays"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2: the entries of `git diff-tree -z --raw` and of `git cat-file --batch` keep each
// name as it is: a space, a newline.
#[test]
fn the_output_of_git_keeps_each_name() {
    let raw = b":100644 100644 aa bb M\0a/~/x y.md\0:000000 120000 00 cc A\0a/~/new\nline\0";
    let got = changes(raw);
    assert_eq!(got.len(), 2);
    assert_eq!(
        (
            got[0].old.as_str(),
            got[0].new.as_str(),
            got[0].path.as_os_str()
        ),
        ("aa", "bb", OsStr::new("a/~/x y.md"))
    );
    assert!(got[1].new_mode == "120000" && got[1].path == "a/~/new\nline");
    let out = b"aa blob 3\nx\ny\nbb blob 0\n\ncc missing\n";
    let blobs = batch(out);
    assert_eq!(blobs.get("aa").map(Vec::as_slice), Some(&b"x\ny"[..]));
    assert_eq!(blobs.get("bb").map(Vec::as_slice), Some(&b""[..]));
    assert!(!blobs.contains_key("cc"));
}

// WRITE-23, NOTESREP-3: a pull brings a note whose backup `name~~` waits for the choice of the user.
// The note and the branch stay as they are, and the status names the backup.
#[test]
fn a_pulled_note_whose_backup_waits_stops_with_its_name() {
    let (base, a, b, locks) = two_clones("backup-waits");
    b_changes_the_notes(&b, &locks);
    std_fs::write(a.join("a/~/x.md~~"), "# x\n").unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(
        matches!(pulled, State::Failed(ref e) if e.contains("x.md~~")),
        "{pulled:?}"
    );
    assert_eq!(read(&a.join("a/~/x.md")), "# x\n");
    assert_eq!(
        git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(),
        "# x",
        "the branch waits"
    );
    let _ = std_fs::remove_dir_all(&base);
}

/// The mark of a pull of the sync to the commit `id` that wrote the notes `written`, as a kill
/// leaves it.
fn mark(a: &Path, id: &str, written: &[&str]) {
    std_fs::create_dir_all(a.join(".git/zendo")).unwrap();
    let paths: String = written.iter().map(|p| format!("{p}\0")).collect();
    std_fs::write(a.join(".git/zendo/pulling"), format!("{id}\n{paths}")).unwrap();
}

// NOTESREP-3, FAIL-1 (B4B-50): a kill stopped a pull of the sync after a note landed and before the
// branch moved. The next interval ends that pull and commits no landed note as a change of this
// machine, so a later edit of the other machine lands with no conflict.
#[test]
fn a_pull_that_a_kill_stopped_ends_at_the_next_interval() {
    let (base, a, b, locks) = two_clones("killed");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    mark(
        &a,
        &git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap(),
        &["a/~/x.md"],
    );
    let x = a.join("a/~/x.md");
    std_fs::write(&x, "# x from b\n").unwrap();
    std_fs::write(b.join("a/~/x.md"), "# x again\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b again", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    let mut w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(read(&x), "# x again\n");
    assert_eq!(read(&a.join("b/new/y.md")), "# y\n");
    let log = git(&a, &["log", "--format=%s"], T).unwrap();
    assert!(
        !log.contains("notes: a"),
        "no commit of this machine: {log}"
    );
    assert!(!a.join(".git/zendo/pulling").exists());
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2, FAIL-2 (B4B-51): the other machine made a link into a long note, and a note into a
// link. Each lands as what it is now, and the next commit has nothing new.
#[test]
fn a_link_and_a_note_that_change_their_kind_land_as_they_are_now() {
    let (base, a, b, locks) = two_clones("kinds");
    unix_fs::symlink("x.md", a.join("a/~/l.md")).unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "a", &locks), Ok(true));
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    let long = "# l is a note now\n".repeat(500);
    std_fs::remove_file(b.join("a/~/l.md")).unwrap();
    std_fs::write(b.join("a/~/l.md"), &long).unwrap();
    std_fs::remove_file(b.join("a/~/gone.md")).unwrap();
    unix_fs::symlink("x.md", b.join("a/~/gone.md")).unwrap();
    assert_eq!(commit_in(&b, &b, "kinds", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    let l = a.join("a/~/l.md");
    assert!(
        std_fs::symlink_metadata(&l).unwrap().is_file() && read(&l) == long,
        "l.md is a note"
    );
    assert_eq!(
        std_fs::read_link(a.join("a/~/gone.md")).unwrap(),
        Path::new("x.md")
    );
    assert_eq!(commit_in(&a, &a.join("a"), "a", &locks), Ok(false));
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2, FAIL-1 (B4B-52): the user moves the branch back with `git reset HEAD~1` over a pull
// that brought a note of another folder. The next pulls work.
#[test]
fn a_reset_of_the_user_over_a_pull_does_not_stop_the_pulls() {
    let (base, a, b, locks) = two_clones("reset-pull");
    b_changes_the_notes(&b, &locks);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    git(&a, &["reset", "-q", "HEAD~1"], T).unwrap();
    std_fs::write(b.join("b/new/z.md"), "# z\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b again", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(read(&a.join("b/new/z.md")), "# z\n");
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-53): a mark of a pull of the sync stays from a kill, and the user runs a
// rebase that stops on a conflict. The sync leaves the rebase of the user, commits nothing, and
// says why.
#[test]
fn a_mark_of_the_sync_leaves_a_rebase_of_the_user() {
    let (base, a, b, locks) = two_clones("mark-rebase");
    rebase_halfway(&a, &b, &locks, &a);
    mark(&a, &git(&a, &["rev-parse", "origin/main"], T).unwrap(), &[]);
    let mut w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert!(
        matches!(w.state(), State::Failed(ref e) if e.contains("rebase")),
        "{:?}",
        w.state()
    );
    assert!(
        a.join(".git/rebase-merge").exists(),
        "the rebase of the user stays"
    );
    assert!(
        !git(&a, &["show", "HEAD:a/~/x.md"], T)
            .unwrap()
            .contains("<<<<<<<")
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-71): a pull stopped after its notes landed, and the user edits a landed
// note before the next interval. The edit is a change of this machine on top of the pulled text,
// not a conflict: the next interval ends the pull and commits the edit.
#[test]
fn an_edit_of_a_landed_note_is_a_change_on_top_of_the_pull() {
    let (base, a, b, locks) = two_clones("edit-landed");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    mark(
        &a,
        &git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap(),
        &["a/~/x.md"],
    );
    let x = a.join("a/~/x.md");
    std_fs::write(&x, "# x from b\nand a line of a\n").unwrap();
    let mut w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(read(&x), "# x from b\nand a line of a\n");
    assert_eq!(
        git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(),
        "# x from b\nand a line of a"
    );
    assert_eq!(read(&a.join("b/new/y.md")), "# y\n");
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2, FAIL-1 (B4B-70): the user commits a backup `name~~` and a repository inside by hand,
// and a pull with a new note of the other machine makes a merge. The merge keeps both entries.
#[test]
fn a_merge_keeps_the_entries_that_the_user_committed() {
    let (base, a, b, locks) = two_clones("merge-keeps");
    std_fs::write(a.join("a/~/x.md~~"), "# a backup\n").unwrap();
    let sub = a.join("a/~/sub");
    std_fs::create_dir_all(&sub).unwrap();
    git(&sub, &["init", "-q"], T).unwrap();
    git(
        &sub,
        &[
            "-c",
            "user.email=t@example.com",
            "-c",
            "user.name=t",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "sub",
        ],
        T,
    )
    .unwrap();
    git(&a, &["add", "a/~/x.md~~", "a/~/sub"], T).unwrap();
    git(&a, &["commit", "-q", "-m", "by hand"], T).unwrap();
    std_fs::write(b.join("b-note.md"), "# b\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(
        git(&a, &["show", "HEAD:a/~/x.md~~"], T).unwrap(),
        "# a backup"
    );
    assert!(
        git(&a, &["ls-tree", "HEAD", "a/~/sub"], T)
            .unwrap()
            .starts_with("160000")
    );
    assert_eq!(git(&a, &["show", "HEAD:b-note.md"], T).unwrap(), "# b");
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2, FAIL-6 (B4B-72): an ignore rule of the user (`*~`, of the templates of GitHub)
// matches the scratchpad folder `~`. Its new note is committed all the same.
#[test]
fn an_ignore_rule_of_the_user_hides_no_note() {
    let (base, a, _, locks) = two_clones("ignored");
    std_fs::write(base.join("ignore"), "*~\n").unwrap();
    git(
        &a,
        &[
            "config",
            "core.excludesFile",
            &base.join("ignore").to_string_lossy(),
        ],
        T,
    )
    .unwrap();
    std_fs::write(a.join("a/~/new.md"), "# new\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
    assert!(git(&a, &["ls-files"], T).unwrap().contains("a/~/new.md"));
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2, NOTESREP-8 (B4B-73, B4B-103): a save of the same size in the same second as the last
// commit goes into the next commit. The second save gets the time of the first: the same size
// and the same time. A copy of a note gets a time of its own only while the note is newer than
// `RECENT`: a round whose commits came later is over that bound, and the next run counts.
#[test]
fn a_save_of_the_same_size_in_the_same_second_is_committed() {
    let (base, a, _, locks) = two_clones("same-second");
    let x = a.join("a/~/x.md");
    let mut n = 0;
    testing::within_three_runs_now(|| {
        n += 1;
        std_fs::write(&x, format!("# first {n:02}\n")).unwrap();
        let time = std_fs::metadata(&x).unwrap().modified().unwrap();
        assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
        std_fs::write(&x, format!("# again {n:02}\n")).unwrap();
        std_fs::File::options()
            .write(true)
            .open(&x)
            .unwrap()
            .set_modified(time)
            .unwrap();
        commit_in(&a, &a.join("a"), "notes", &locks).unwrap();
        let took = time.elapsed().unwrap_or_default();
        let got = git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap();
        if got != format!("# again {n:02}") {
            testing::over("the commits after the first save", took, mirror::RECENT)?;
            panic!("the save of the same size and time is not in the commit: {got}");
        }
        Ok(())
    });
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-100, B4B-112): a write of a pull fails. The mark names only the notes
// that hold the pulled text, so a note whose write failed and that the user edits then is a
// conflict, and the remote keeps its text. (The order of a kill between two writes is the test
// `the_mark_names_a_note_only_after_its_write`.)
#[test]
fn a_note_whose_write_failed_is_not_taken_as_landed() {
    let (base, a, b, locks) = two_clones("half-landed");
    b_changes_the_notes(&b, &locks);
    let folder = a.join("b/new");
    std_fs::create_dir_all(&folder).unwrap();
    std_fs::set_permissions(&folder, PermissionsExt::from_mode(0o555)).unwrap();
    let pulled = pull_push_in(&a, &locks);
    std_fs::set_permissions(&folder, PermissionsExt::from_mode(0o755)).unwrap();
    assert!(
        matches!(pulled, State::Failed(ref e) if e.contains("y.md")),
        "{pulled:?}"
    );
    assert_eq!(
        read(&a.join("a/~/x.md")),
        "# x from b\n",
        "the note before it landed"
    );
    std_fs::write(folder.join("y.md"), "# y of a\n").unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(
        matches!(pulled, State::Conflict(ref e) if e.contains("b/new/y.md")),
        "{pulled:?}"
    );
    assert_eq!(
        git(&base.join("remote.git"), &["show", "main:b/new/y.md"], T).unwrap(),
        "# y"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// FAIL-1, NOTESREP-3 (B4B-104): a stopped pull waits, and the user sets a landed note back to its
// old text. The undo is a change of this machine: it stays and goes into the next commit.
#[test]
fn an_undo_of_a_landed_note_stays() {
    let (base, a, b, locks) = two_clones("undo");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    mark(
        &a,
        &git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap(),
        &["a/~/x.md"],
    );
    let x = a.join("a/~/x.md");
    assert_eq!(
        read(&x),
        "# x\n",
        "the old text, after an undo of the landed one"
    );
    let mut w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(read(&x), "# x\n");
    assert_eq!(
        git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(),
        "# x"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-101): a stopped pull waits, and the user edits a landed note and commits
// it by hand. The commit is a change on top of the pulled text: no conflict.
#[test]
fn a_commit_by_hand_of_a_landed_note_is_no_conflict() {
    let (base, a, b, locks) = two_clones("by-hand-landed");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    mark(
        &a,
        &git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap(),
        &["a/~/x.md"],
    );
    let x = a.join("a/~/x.md");
    std_fs::write(&x, "# x from b\nand a line of a\n").unwrap();
    git(&a, &["commit", "-q", "-m", "by hand", "--", "a/~/x.md"], T).unwrap();
    let mut w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(
        git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(),
        "# x from b\nand a line of a"
    );
    assert_eq!(read(&a.join("b/new/y.md")), "# y\n");
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-100): the land makes the mark before its first write, and names each
// note in it only when the note holds the pulled text: after a kill, the list holds no note that
// still has its old text.
#[test]
fn the_mark_names_a_note_only_after_its_write() {
    let (base, a, b, locks) = two_clones("mark-order");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    let (head, up) = (
        git(&a, &["rev-parse", "HEAD"], T).unwrap(),
        git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap(),
    );
    let changes = diff(&a, &head, &up).unwrap();
    let pulled = [
        ("a/~/x.md", Some("# x from b\n")),
        ("a/~/gone.md", None),
        ("b/new/y.md", Some("# y\n")),
    ];
    let calls = RefCell::new(Vec::new());
    let mark = |note: Option<&OsString>| {
        let now = |path: &str| std_fs::read_to_string(a.join(path)).ok();
        match note {
            None => assert_eq!(
                now("a/~/x.md").as_deref(),
                Some("# x\n"),
                "the mark comes before the first write"
            ),
            Some(note) => {
                let path = note.to_string_lossy();
                let (_, text) = pulled.iter().find(|(p, _)| *p == path).unwrap();
                assert_eq!(
                    now(&path).as_deref(),
                    *text,
                    "{path} holds the pulled text when the mark names it"
                );
            }
        }
        calls.borrow_mut().push(note.cloned());
        Ok(())
    };
    let landed = land(&a, &changes, &locks, &HashSet::new(), &mark).unwrap();
    assert!(landed.iter().all(|l| *l == Landed::Wrote), "{landed:?}");
    assert_eq!(calls.borrow().len(), 4);
    assert_eq!(calls.borrow()[0], None);
    let _ = std_fs::remove_dir_all(&base);
}

// FAIL-1, NOTESREP-3 (B4B-110, B4B-101): the edits here of two notes were never committed; the
// other machine changed one and deleted the other. The sync keeps the text of this machine of each
// in the repo, and the message names both notes, says which the other machine deleted, and gives
// commands that show each text; they work after the conflict ends too.
#[test]
fn a_conflict_keeps_the_text_of_this_machine() {
    let (base, a, b, locks) = two_clones("keeps");
    b_changes_the_notes(&b, &locks);
    std_fs::write(a.join("a/~/x.md"), "# x edited here\n").unwrap();
    std_fs::write(a.join("a/~/gone.md"), "# gone, edited here\n").unwrap();
    let pulled = pull_push_in(&a, &locks);
    let State::Conflict(told) = &pulled else {
        panic!("{pulled:?}")
    };
    assert!(
        told.contains("a/~/x.md") && told.contains("a/~/gone.md: the other machine deleted it"),
        "{told}"
    );
    let texts: Vec<String> = told_steps(&pulled)
        .iter()
        .map(|t| String::from_utf8_lossy(t).into_owned())
        .collect();
    for text in ["# x from b\n", "# x edited here\n", "# gone, edited here\n"] {
        assert!(texts.iter().any(|t| t == text), "{text:?} in {texts:?}");
    }
    std_fs::write(a.join("a/~/x.md"), "# x from b\n").unwrap();
    std_fs::remove_file(a.join("a/~/gone.md")).unwrap();
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    git(&a, &["gc", "-q", "--prune=now"], T).unwrap();
    let after: Vec<String> = told_steps(&pulled)
        .iter()
        .map(|t| String::from_utf8_lossy(t).into_owned())
        .collect();
    assert!(
        after.iter().any(|t| t == "# x edited here\n"),
        "the text here stays in the repo: {after:?}"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-6 (B4B-101): a note whose name is not UTF-8 changed on both machines. The
// commands of the message work, and a note with the text of the other machine ends the conflict.
// The file system of macOS (APFS) takes no name that is not UTF-8: the test runs elsewhere.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_conflict_on_a_name_that_is_not_utf8_has_working_steps() {
    use std::os::unix::ffi::OsStrExt;
    let (base, a, b, locks) = two_clones("not-utf8");
    let name = ffi::OsStr::from_bytes(b"a/~/bad\xffutf.md");
    std_fs::write(a.join(name), "# one\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "a", &locks), Ok(true));
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    std_fs::write(b.join(name), "# from b\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    std_fs::write(a.join(name), "# from a\n").unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert_eq!(
        told_steps(&pulled),
        [b"# from b\n".to_vec(), b"# from a\n".to_vec()]
    );
    std_fs::write(a.join(name), "# from b\n").unwrap();
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3 (B4B-111): the conflict is in the repo, not only in the worker: an offline interval
// and a new worker (a restart) commit nothing while it is open, and show it.
#[test]
fn a_conflict_stays_offline_and_after_a_restart() {
    let (base, a, b, locks) = two_clones("stays");
    b_changes_the_notes(&b, &locks);
    std_fs::write(a.join("a/~/x.md"), "# x edited here\n").unwrap();
    let worker = || {
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone())
    };
    let mut w = worker();
    w.step();
    assert!(matches!(w.state(), State::Conflict(_)), "{:?}", w.state());
    let head = git(&a, &["rev-parse", "HEAD"], T).unwrap();
    std_fs::write(a.join("a/~/new.md"), "# new\n").unwrap();
    std_fs::rename(base.join("remote.git"), base.join("away.git")).unwrap();
    w.step();
    w.step();
    assert!(
        matches!(w.state(), State::Conflict(_)),
        "offline, the status shows the conflict: {:?}",
        w.state()
    );
    std_fs::rename(base.join("away.git"), base.join("remote.git")).unwrap();
    let mut restarted = worker();
    restarted.step();
    assert!(
        matches!(restarted.state(), State::Conflict(_)),
        "{:?}",
        restarted.state()
    );
    assert_eq!(
        git(&a, &["rev-parse", "HEAD"], T).unwrap(),
        head,
        "no commit while the conflict is open"
    );
    std_fs::write(a.join("a/~/x.md"), "# x from b\n").unwrap();
    restarted.step();
    assert_eq!(restarted.state(), State::Synced);
    restarted.step();
    assert_eq!(
        git(&base.join("remote.git"), &["show", "main:a/~/new.md"], T).unwrap(),
        "# new"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// FAIL-1, NOTESREP-3 (B4B-130): the ref of the kept texts holds an object that is no commit, as a
// git that failed to read it would see it. The sync does not replace the ref, and the message
// says that the text here is not kept.
#[test]
fn a_ref_of_the_kept_texts_that_does_not_read_is_not_replaced() {
    let (base, a, b, locks) = two_clones("bad-ref");
    let earlier = git(&a, &["hash-object", "-w", "a/~/x.md"], T).unwrap();
    git(&a, &["update-ref", "refs/zendo/conflicts", &earlier], T).unwrap();
    b_changes_the_notes(&b, &locks);
    std_fs::write(a.join("a/~/x.md"), "# x edited here\n").unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(
        matches!(pulled, State::Conflict(ref e) if e.contains("not in the repo")),
        "{pulled:?}"
    );
    assert_eq!(
        git(&a, &["rev-parse", "refs/zendo/conflicts"], T).unwrap(),
        earlier,
        "the ref stays"
    );
    let _ = std_fs::remove_dir_all(&base);
}

/// A conflict on an edit of `x.md` of `a` that was never committed, and the note with the text of
/// the other machine after it; a new note `other.md`. The worker of `a`.
fn a_conflict_that_the_note_ends(name: &str) -> (PathBuf, PathBuf, PathBuf, Worker) {
    let (base, a, b, locks) = two_clones(name);
    b_changes_the_notes(&b, &locks);
    let x = a.join("a/~/x.md");
    std_fs::write(&x, "# x edited here\n").unwrap();
    let w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.set(pull_push_in(&a, &locks));
    assert!(matches!(w.state(), State::Conflict(_)), "{:?}", w.state());
    std_fs::write(&x, "# x from b\n").unwrap();
    std_fs::write(a.join("a/~/other.md"), "# other\n").unwrap();
    (base, a, b, w)
}

// NOTESREP-3, NOTESREP-2 (B4B-131): the user removes the remote during a conflict, to keep the notes
// here only. The conflict ends, and the next interval commits.
#[test]
fn a_conflict_ends_when_the_remote_goes() {
    let (base, a, _, mut w) = a_conflict_that_the_note_ends("no-remote");
    git(&a, &["remote", "remove", "origin"], T).unwrap();
    w.step();
    assert_eq!(w.state(), State::Local);
    w.step();
    assert_eq!(
        git(&a, &["show", "HEAD:a/~/other.md"], T).unwrap(),
        "# other"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, NOTESREP-9 (B4B-131): offline, a conflict whose note holds the text of the other
// machine of the last fetch ends with no network; the next interval commits.
#[test]
fn a_conflict_ends_offline_when_the_note_holds_the_fetched_text() {
    let (base, a, _, mut w) = a_conflict_that_the_note_ends("offline-ends");
    std_fs::rename(base.join("remote.git"), base.join("away.git")).unwrap();
    w.step();
    assert!(matches!(w.state(), State::Offline(_)), "{:?}", w.state());
    w.step();
    assert_eq!(
        git(&a, &["show", "HEAD:a/~/other.md"], T).unwrap(),
        "# other"
    );
    assert_eq!(
        git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(),
        "# x from b"
    );
    let _ = std_fs::remove_dir_all(&base);
}

/// A pull that a kill stopped after it wrote `x.md` (the mark names it; the user then set it back
/// to its old text), and an edit here of `gone.md`, which the other machine deleted: the first
/// interval of the worker of `a` opens a conflict on `gone.md`.
fn a_conflict_beside_a_stopped_pull(name: &str) -> (PathBuf, PathBuf, Worker) {
    let (base, a, b, locks) = two_clones(name);
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    mark(
        &a,
        &git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap(),
        &["a/~/x.md"],
    );
    assert_eq!(
        read(&a.join("a/~/x.md")),
        "# x\n",
        "the undo of the landed text"
    );
    std_fs::write(a.join("a/~/gone.md"), "# gone, edited here\n").unwrap();
    let mut w = Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks);
    w.step();
    assert!(
        matches!(w.state(), State::Conflict(ref e) if e.contains("gone.md")),
        "{:?}",
        w.state()
    );
    (base, a, w)
}

// FAIL-1, NOTESREP-3 (B4B-160): offline, a conflict ends beside a pull that a kill stopped. The
// note that the stopped pull wrote and that the user set back keeps the text of the user.
#[test]
fn an_offline_end_of_a_conflict_keeps_a_note_of_a_stopped_pull() {
    let (base, a, mut w) = a_conflict_beside_a_stopped_pull("offline-mark");
    std_fs::rename(base.join("remote.git"), base.join("away.git")).unwrap();
    std_fs::remove_file(a.join("a/~/gone.md")).unwrap();
    w.step();
    assert!(matches!(w.state(), State::Offline(_)), "{:?}", w.state());
    assert_eq!(read(&a.join("a/~/x.md")), "# x\n");
    std_fs::rename(base.join("away.git"), base.join("remote.git")).unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(
        git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(),
        "# x"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2, NOTESREP-3 (B4B-160, B4B-200): the remote goes during a conflict beside a pull that
// a kill stopped. The conflict stays, with no flip of the state and no commit, until the note holds
// the text of the other machine; then the state stays `Local`, and the notes are committed.
#[test]
fn the_end_of_a_conflict_with_no_remote_stays() {
    let (base, a, mut w) = a_conflict_beside_a_stopped_pull("no-remote-mark");
    git(&a, &["remote", "remove", "origin"], T).unwrap();
    std_fs::write(a.join("a/~/other.md"), "# other\n").unwrap();
    let mut states = |n: usize| -> Vec<State> {
        (0..n)
            .map(|_| {
                w.step();
                w.state()
            })
            .collect()
    };
    let open = states(3);
    assert!(
        open.iter().all(|s| matches!(s, State::Conflict(_))),
        "{open:?}"
    );
    assert!(
        git(&a, &["show", "HEAD:a/~/other.md"], T).is_err(),
        "no commit while the conflict is open"
    );
    std_fs::remove_file(a.join("a/~/gone.md")).unwrap();
    let ended = states(3);
    assert!(ended.iter().all(|s| *s == State::Local), "{ended:?}");
    assert_eq!(
        git(&a, &["show", "HEAD:a/~/other.md"], T).unwrap(),
        "# other"
    );
    assert!(git(&a, &["show", "HEAD:a/~/gone.md"], T).is_err());
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, NOTESREP-2, FAIL-1 (B4B-180): with no remote, a pull that a kill stopped ends with no
// network: the branch takes its commit, so the notes that it wrote are no changes of this machine.
// When the remote comes back with a newer text of such a note, it lands with no conflict.
#[test]
fn a_stopped_pull_ends_with_no_remote_and_the_remote_comes_back() {
    let (base, a, b, locks) = two_clones("no-remote-ends-pull");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    let up = git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap();
    mark(&a, &up, &["a/~/x.md"]);
    std_fs::write(a.join("a/~/x.md"), "# x from b\n").unwrap();
    std_fs::write(a.join("a/~/gone.md"), "# gone, edited here\n").unwrap();
    let mut w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert!(
        matches!(w.state(), State::Conflict(ref e) if e.contains("gone.md")),
        "{:?}",
        w.state()
    );
    let url = git(&a, &["remote", "get-url", "origin"], T).unwrap();
    git(&a, &["remote", "remove", "origin"], T).unwrap();
    for _ in 0..3 {
        w.step();
        assert!(matches!(w.state(), State::Conflict(_)), "{:?}", w.state());
    }
    std_fs::remove_file(a.join("a/~/gone.md")).unwrap();
    for _ in 0..2 {
        w.step();
        assert_eq!(w.state(), State::Local);
    }
    assert!(
        git(&a, &["merge-base", "--is-ancestor", &up, "HEAD"], T).is_ok(),
        "the branch has the commit of the stopped pull"
    );
    std_fs::write(b.join("a/~/x.md"), "# x from b 2\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b again", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    git(&a, &["remote", "add", "origin", &url], T).unwrap();
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    git(&a, &["branch", "-q", "--set-upstream-to=origin/main"], T).unwrap();
    std_fs::write(a.join("a/~/new.md"), "# new\n").unwrap();
    for _ in 0..2 {
        w.step();
    }
    assert_eq!(w.state(), State::Synced);
    assert_eq!(read(&a.join("a/~/x.md")), "# x from b 2\n");
    assert_eq!(read(&a.join("b/new/y.md")), "# y\n");
    assert_eq!(
        git(&base.join("remote.git"), &["show", "main:a/~/new.md"], T).unwrap(),
        "# new"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, ASYNC-1 (answer of the user of 2026-12-08): each interval during a conflict tells the
// conflict again, also with the same text, because another message may have taken its place.
#[test]
fn each_interval_of_a_conflict_tells_it_again() {
    let (base, a, b, locks) = two_clones("told-again");
    b_changes_the_notes(&b, &locks);
    std_fs::write(a.join("a/~/x.md"), "# x edited here\n").unwrap();
    let w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.set(pull_push_in(&a, &locks));
    assert!(matches!(w.state(), State::Conflict(_)), "{:?}", w.state());
    let s = Syncer::start(w, Duration::from_millis(200));
    let told = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&told);
    s.tell(Box::new(move |label| heard.lock().unwrap().push(label)));
    let conflicts = || {
        told.lock()
            .unwrap()
            .iter()
            .filter(|l| l.as_deref().is_some_and(|l| l.contains("conflict")))
            .count()
    };
    waits::wait_until("the conflict is told at three intervals", || {
        conflicts() >= 3
    });
    drop(s.finish());
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-200): with no remote, a pull that a kill stopped meets an edit here of a
// note that it changes. That is a conflict, as online: it stays, and when the remote comes back,
// no commit puts the edit here over the text of the other machine.
#[test]
fn an_edit_that_meets_a_stopped_pull_with_no_remote_is_a_conflict() {
    let (base, a, b, locks) = two_clones("no-remote-edit");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    mark(&a, &git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap(), &[]);
    std_fs::write(a.join("a/~/x.md"), "# x edited here\n").unwrap();
    let url = git(&a, &["remote", "get-url", "origin"], T).unwrap();
    git(&a, &["remote", "remove", "origin"], T).unwrap();
    let mut w =
        Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    for _ in 0..3 {
        w.step();
        assert!(
            matches!(w.state(), State::Conflict(ref e) if e.contains("a/~/x.md")),
            "{:?}",
            w.state()
        );
    }
    git(&a, &["remote", "add", "origin", &url], T).unwrap();
    std_fs::write(a.join("a/~/new.md"), "# new\n").unwrap();
    for _ in 0..3 {
        w.step();
    }
    assert!(matches!(w.state(), State::Conflict(_)), "{:?}", w.state());
    assert_eq!(
        git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(),
        "# x from b"
    );
    assert_eq!(read(&a.join("a/~/x.md")), "# x edited here\n");
    let _ = std_fs::remove_dir_all(&base);
}
