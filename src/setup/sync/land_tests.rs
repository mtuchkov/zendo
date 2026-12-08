//! The pull lands in the notes through zendo, each test with its repos and its lock files in a
//! folder of its own.
use super::*;
use std::os::unix::fs::MetadataExt;

const T: Duration = Duration::from_secs(10);

/// A bare remote and two clones `a` and `b` with a first commit of `a/~/x.md` and `a/~/gone.md`,
/// and the folder of the lock files of the test `name`; an earlier run leaves nothing. The config
/// of each clone names the author and signs nothing, whatever the config of the user says.
fn two_clones(name: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let base = crate::runtime::test_folder::temp(&format!("zendo-sync-land-{name}"));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    git(&base, &["init", "-q", "--bare", "-b", "main", "remote.git"], T).unwrap();
    let (a, b, locks) = (base.join("a"), base.join("b"), base.join("locks"));
    for clone in [&a, &b] {
        git(&base, &["clone", "-q", "remote.git", &clone.to_string_lossy()], T).unwrap();
        for (key, value) in [("user.email", "t@example.com"), ("user.name", "t"), ("commit.gpgsign", "false")] {
            git(clone, &["config", key, value], T).unwrap();
        }
        git(clone, &["checkout", "-q", "-B", "main"], T).unwrap();
    }
    std::fs::create_dir_all(a.join("a/~")).unwrap();
    std::fs::write(a.join("a/~/x.md"), "# x\n").unwrap();
    std::fs::write(a.join("a/~/gone.md"), "# gone\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    (base, a, b, locks)
}

/// `b` changes `x.md` of the folder of `a` (as a consolidate of another machine does), deletes
/// `gone.md`, adds a note in a new folder, and pushes.
fn b_changes_the_notes(b: &Path, locks: &Path) {
    std::fs::write(b.join("a/~/x.md"), "# x from b\n").unwrap();
    std::fs::remove_file(b.join("a/~/gone.md")).unwrap();
    std::fs::create_dir_all(b.join("b/new")).unwrap();
    std::fs::write(b.join("b/new/y.md"), "# y\n").unwrap();
    assert_eq!(commit_in(b, b, "notes of b", locks), Ok(true));
    assert_eq!(pull_push_in(b, locks), State::Synced);
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| format!("({e})"))
}

// NOTESREP-2, WRITE-8, WRITE-17: what a pull brings lands in the notes: a changed note in place
// (it keeps its identity), a new note in a new folder, and a deleted note with its empty folder.
#[test]
fn a_pull_lands_in_the_notes() {
    let (base, a, b, locks) = two_clones("lands");
    let inode = std::fs::metadata(a.join("a/~/x.md")).unwrap().ino();
    b_changes_the_notes(&b, &locks);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(read(&a.join("a/~/x.md")), "# x from b\n");
    assert_eq!(std::fs::metadata(a.join("a/~/x.md")).unwrap().ino(), inode, "the note keeps its identity");
    assert!(!a.join("a/~/gone.md").exists());
    assert_eq!(read(&a.join("b/new/y.md")), "# y\n");
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(false), "the landed notes are no change");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-3: a pull brings another text of a note that changed here since the last commit. The
// sync stops with a conflict that names the note, the note keeps the text of this machine, and no
// commit takes it over the text of the other machine. When the note gets the text of the other
// machine, the next interval syncs again.
#[test]
fn a_note_changed_here_and_there_stops_the_sync() {
    let (base, a, b, locks) = two_clones("here");
    b_changes_the_notes(&b, &locks);
    let x = a.join("a/~/x.md");
    std::fs::write(&x, "# x from a\n").unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(matches!(pulled, State::Conflict(ref e) if e.contains("a/~/x.md")), "{pulled:?}");
    assert!(pulled.label().is_some_and(|l| l.contains("a/~/x.md")));
    assert_eq!(read(&x), "# x from a\n");
    let mut w = Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.set(pulled);
    w.step();
    assert!(matches!(w.state(), State::Conflict(_)), "{:?}", w.state());
    assert_eq!(read(&x), "# x from a\n");
    assert_ne!(git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(), "# x from a", "no commit takes the text of this machine");
    assert_eq!(git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(), "# x from b");
    std::fs::write(&x, "# x from b\n").unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    std::fs::write(&x, "# x from a and b\n").unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(), "# x from a and b");
    let _ = std::fs::remove_dir_all(&base);
}

// WRITE-17, NOTESREP-3 (B4B-32): the pull does not write a note that a write of zendo holds, and
// the branch waits for it: a commit of the user with `-a` meanwhile keeps the remote edits, and the
// next interval lands the note.
#[test]
fn a_note_that_a_write_holds_lands_at_the_next_interval() {
    let (base, a, b, locks) = two_clones("held");
    b_changes_the_notes(&b, &locks);
    let x = a.join("a/~/x.md");
    let held = crate::atomic::lock(&locks, &x).unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(pulled.label().is_none(), "a note that a write holds is no problem: {pulled:?}");
    assert_eq!(read(&x), "# x\n");
    assert_eq!(read(&a.join("b/new/y.md")), "# y\n", "the other notes land");
    let status = git(&a, &["status", "--porcelain"], T).unwrap();
    assert!(!status.contains("x.md"), "no change of x that nobody made: {status}");
    git(&a, &["commit", "-q", "-a", "-m", "by hand"], T).unwrap();
    drop(held);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(read(&x), "# x from b\n");
    for (path, text) in [("a/~/x.md", "# x from b"), ("b/new/y.md", "# y")] {
        assert_eq!(git(&a, &["show", &format!("HEAD:{path}")], T).unwrap(), text);
    }
    assert!(git(&a, &["show", "HEAD:a/~/gone.md"], T).is_err());
    let _ = std::fs::remove_dir_all(&base);
}

// FAIL-1, NOTESREP-2: when the notes cannot get what a pull brought, the sync shows the failure,
// the branch does not move, and the next pull lands it: no commit takes the old note back.
#[test]
fn what_a_pull_brought_lands_after_a_failure() {
    let (base, a, b, locks) = two_clones("retry");
    b_changes_the_notes(&b, &locks);
    let broken = base.join("not-a-folder");
    std::fs::write(&broken, "").unwrap();
    assert!(matches!(pull_push_in(&a, &broken), State::Failed(ref e) if e.contains("lock folder")));
    assert_eq!(read(&a.join("a/~/x.md")), "# x\n");
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(false));
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(read(&a.join("a/~/x.md")), "# x from b\n");
    assert_eq!(git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(), "# x from b");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-30): the user moves the branch back with `git reset HEAD~1`. The sync
// takes the notes as they are: the typed text stays, and the next commit has it.
#[test]
fn a_reset_of_the_user_lands_nothing() {
    let (base, a, _, locks) = two_clones("reset");
    let x = a.join("a/~/x.md");
    std::fs::write(&x, "# x v2 typed\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
    git(&a, &["reset", "-q", "HEAD~1"], T).unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
    assert_eq!(read(&x), "# x v2 typed\n");
    assert_eq!(git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(), "# x v2 typed");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-31): the user commits by hand, and then zendo saves a committed note:
// no conflict, and the save goes into the next commit.
#[test]
fn a_commit_of_the_user_and_a_save_are_no_conflict() {
    let (base, a, _, locks) = two_clones("by-hand");
    let x = a.join("a/~/x.md");
    std::fs::write(&x, "# x v2\n").unwrap();
    git(&a, &["commit", "-q", "-a", "-m", "by hand"], T).unwrap();
    crate::atomic::in_place(&locks, &x, "# x v3 saved\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(), "# x v3 saved");
    let _ = std::fs::remove_dir_all(&base);
}

/// `b` pushes `x.md` "# x from b"; `a` commits "# x from a" and starts a rebase onto it in the
/// work tree `tree` that stops on the conflict.
fn rebase_halfway(a: &Path, b: &Path, locks: &Path, tree: &Path) {
    std::fs::write(b.join("a/~/x.md"), "# x from b\n").unwrap();
    assert_eq!(commit_in(b, &b.join("a"), "b", locks), Ok(true));
    assert_eq!(pull_push_in(b, locks), State::Synced);
    std::fs::write(a.join("a/~/x.md"), "# x from a\n").unwrap();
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
    std::fs::write(&y, "# y typed\n").unwrap();
    let made = commit_in(&a, &a.join("a"), "notes", &locks);
    assert!(matches!(made, Err(ref e) if e.contains("rebase")), "{made:?}");
    assert_eq!(read(&y), "# y typed\n");
    assert!(a.join(".git/rebase-merge").exists(), "the rebase of the user stays");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-30): a pull of the sync that a kill stopped halfway: the next interval
// ends it, commits the typed note on the branch, and no later interval writes older text over it.
#[test]
fn a_pull_of_the_sync_stopped_halfway_ends_at_the_next_interval() {
    let (base, a, b, locks) = two_clones("sync-rebase");
    let stage = Stage::of(&a).unwrap();
    rebase_halfway(&a, &b, &locks, &stage.tree());
    stage.pulling(true).unwrap();
    let y = a.join("a/~/y.md");
    std::fs::write(&y, "# y typed\n").unwrap();
    let mut w = Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    w.step();
    assert!(matches!(w.state(), State::Conflict(ref e) if e.contains("a/~/x.md")), "{:?}", w.state());
    assert!(!a.join(".git/rebase-merge").exists());
    assert_eq!(git(&a, &["symbolic-ref", "--short", "HEAD"], T).unwrap(), "main");
    assert_eq!(git(&a, &["show", "HEAD:a/~/y.md"], T).unwrap(), "# y typed");
    assert_eq!(read(&y), "# y typed\n");
    assert_eq!(read(&a.join("a/~/x.md")), "# x from a\n");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-2: the entries of `git diff-tree -z --raw` and of `git cat-file --batch` keep each
// name as it is: a space, a newline.
#[test]
fn the_output_of_git_keeps_each_name() {
    let raw = b":100644 100644 aa bb M\0a/~/x y.md\0:000000 120000 00 cc A\0a/~/new\nline\0";
    let got = changes(raw);
    assert_eq!(got.len(), 2);
    assert_eq!((got[0].old.as_str(), got[0].new.as_str(), got[0].path.as_os_str()), ("aa", "bb", OsStr::new("a/~/x y.md")));
    assert!(got[1].link() && got[1].path == "a/~/new\nline");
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
    std::fs::write(a.join("a/~/x.md~~"), "# x\n").unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(matches!(pulled, State::Failed(ref e) if e.contains("x.md~~")), "{pulled:?}");
    assert_eq!(read(&a.join("a/~/x.md")), "# x\n");
    assert_eq!(git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(), "# x", "the branch waits");
    let _ = std::fs::remove_dir_all(&base);
}
