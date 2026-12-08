//! The pull lands in the notes through zendo, each test with its repos and its lock files in a
//! folder of its own.
use super::*;
use std::collections::HashSet;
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

/// The step that the conflict `state` names for its first note, run by a shell as the user pastes
/// it: its output.
fn told_step(state: &State) -> String {
    let State::Conflict(told) = state else { panic!("no conflict: {state:?}") };
    let step = told.split('`').find(|part| part.starts_with("git ")).unwrap_or_else(|| panic!("a command in {told}"));
    let out = std::process::Command::new("sh").args(["-c", step]).output().unwrap();
    assert!(out.status.success(), "{step}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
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
    std::fs::write(&x, "# x from a\n").unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(matches!(pulled, State::Conflict(ref e) if e.contains("a/~/x.md")), "{pulled:?}");
    assert!(pulled.label().is_some_and(|l| l.contains("a/~/x.md")));
    let mut w = Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.set(pulled);
    let head = git(&a, &["rev-parse", "HEAD"], T).unwrap();
    std::fs::write(a.join("a/~/other.md"), "# other\n").unwrap();
    w.step();
    assert!(matches!(w.state(), State::Conflict(_)), "{:?}", w.state());
    assert_eq!(read(&x), "# x from a\n");
    assert_eq!(git(&a, &["rev-parse", "HEAD"], T).unwrap(), head, "no commit while the sync stops");
    assert_eq!(git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(), "# x from b");
    std::fs::write(&x, told_step(&w.state())).unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    std::fs::write(&x, "# x from a and b\n").unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(), "# x from a and b");
    assert_eq!(git(&base.join("remote.git"), &["show", "main:a/~/other.md"], T).unwrap(), "# other");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-6 (B4B-101, B4B-102): this machine committed its text of a note whose name has a
// space and a quote, and the other machine changed it too. The step of the message works in a
// shell, and a note with the text of the other machine ends the conflict with no commit: the
// merge takes that text.
#[test]
fn a_committed_conflict_ends_when_the_note_holds_the_other_text() {
    let (base, a, b, locks) = two_clones("committed-both");
    let name = "a/~/it's my note.md";
    std::fs::write(a.join(name), "# mine\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "a", &locks), Ok(true));
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    std::fs::write(b.join(name), "# from b\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    std::fs::write(a.join(name), "# from a\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "a", &locks), Ok(true));
    let mut w = Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert!(matches!(w.state(), State::Conflict(ref e) if e.contains("it's my note.md")), "{:?}", w.state());
    std::fs::write(a.join(name), told_step(&w.state())).unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(git(&base.join("remote.git"), &["show", &format!("main:{name}")], T).unwrap(), "# from b");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-6 (B4B-101): the other machine deleted a note that this machine edited. The
// message says so, and a delete here ends the conflict.
#[test]
fn a_note_deleted_there_and_edited_here_ends_with_a_delete() {
    let (base, a, b, locks) = two_clones("deleted-there");
    b_changes_the_notes(&b, &locks);
    let gone = a.join("a/~/gone.md");
    std::fs::write(&gone, "# gone, edited here\n").unwrap();
    let mut w = Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert!(matches!(w.state(), State::Conflict(ref e) if e.contains("the other machine deleted a/~/gone.md")), "{:?}", w.state());
    std::fs::remove_file(&gone).unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert!(git(&base.join("remote.git"), &["show", "main:a/~/gone.md"], T).is_err());
    let _ = std::fs::remove_dir_all(&base);
}

// WRITE-17, NOTESREP-3 (B4B-32, B4B-50): a write of zendo holds a note of a pull. No note of the
// pull lands and the branch waits, so `git status` shows nothing that nobody made; a later edit of
// the other machine then lands with the rest at the next interval, with no conflict.
#[test]
fn a_note_that_a_write_holds_lands_at_the_next_interval() {
    let (base, a, b, locks) = two_clones("held");
    b_changes_the_notes(&b, &locks);
    let x = a.join("a/~/x.md");
    let held = crate::atomic::lock(&locks, &x).unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(pulled.label().is_none(), "a note that a write holds is no problem: {pulled:?}");
    assert_eq!(read(&x), "# x\n");
    assert!(!a.join("b/new/y.md").exists() && a.join("a/~/gone.md").exists(), "no note of the pull lands");
    assert_eq!(git(&a, &["status", "--porcelain"], T).unwrap(), "", "no change that nobody made");
    std::fs::write(b.join("b/new/y.md"), "# y again\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b again", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    drop(held);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(read(&x), "# x from b\n");
    assert_eq!(read(&a.join("b/new/y.md")), "# y again\n");
    assert!(!a.join("a/~/gone.md").exists());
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

// NOTESREP-2: the entries of `git diff-tree -z --raw` and of `git cat-file --batch` keep each
// name as it is: a space, a newline.
#[test]
fn the_output_of_git_keeps_each_name() {
    let raw = b":100644 100644 aa bb M\0a/~/x y.md\0:000000 120000 00 cc A\0a/~/new\nline\0";
    let got = changes(raw);
    assert_eq!(got.len(), 2);
    assert_eq!((got[0].old.as_str(), got[0].new.as_str(), got[0].path.as_os_str()), ("aa", "bb", OsStr::new("a/~/x y.md")));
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
    std::fs::write(a.join("a/~/x.md~~"), "# x\n").unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(matches!(pulled, State::Failed(ref e) if e.contains("x.md~~")), "{pulled:?}");
    assert_eq!(read(&a.join("a/~/x.md")), "# x\n");
    assert_eq!(git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(), "# x", "the branch waits");
    let _ = std::fs::remove_dir_all(&base);
}

/// The mark of a pull of the sync to the commit `id` that wrote the notes `written`, as a kill
/// leaves it.
fn mark(a: &Path, id: &str, written: &[&str]) {
    std::fs::create_dir_all(a.join(".git/zendo")).unwrap();
    let paths: String = written.iter().map(|p| format!("{p}\0")).collect();
    std::fs::write(a.join(".git/zendo/pulling"), format!("{id}\n{paths}")).unwrap();
}

// NOTESREP-3, FAIL-1 (B4B-50): a kill stopped a pull of the sync after a note landed and before the
// branch moved. The next interval ends that pull and commits no landed note as a change of this
// machine, so a later edit of the other machine lands with no conflict.
#[test]
fn a_pull_that_a_kill_stopped_ends_at_the_next_interval() {
    let (base, a, b, locks) = two_clones("killed");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    mark(&a, &git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap(), &["a/~/x.md"]);
    let x = a.join("a/~/x.md");
    std::fs::write(&x, "# x from b\n").unwrap();
    std::fs::write(b.join("a/~/x.md"), "# x again\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b again", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    let mut w = Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(read(&x), "# x again\n");
    assert_eq!(read(&a.join("b/new/y.md")), "# y\n");
    let log = git(&a, &["log", "--format=%s"], T).unwrap();
    assert!(!log.contains("notes: a"), "no commit of this machine: {log}");
    assert!(!a.join(".git/zendo/pulling").exists());
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-2, FAIL-2 (B4B-51): the other machine made a link into a long note, and a note into a
// link. Each lands as what it is now, and the next commit has nothing new.
#[test]
fn a_link_and_a_note_that_change_their_kind_land_as_they_are_now() {
    let (base, a, b, locks) = two_clones("kinds");
    std::os::unix::fs::symlink("x.md", a.join("a/~/l.md")).unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "a", &locks), Ok(true));
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    let long = "# l is a note now\n".repeat(500);
    std::fs::remove_file(b.join("a/~/l.md")).unwrap();
    std::fs::write(b.join("a/~/l.md"), &long).unwrap();
    std::fs::remove_file(b.join("a/~/gone.md")).unwrap();
    std::os::unix::fs::symlink("x.md", b.join("a/~/gone.md")).unwrap();
    assert_eq!(commit_in(&b, &b, "kinds", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    let l = a.join("a/~/l.md");
    assert!(std::fs::symlink_metadata(&l).unwrap().is_file() && read(&l) == long, "l.md is a note");
    assert_eq!(std::fs::read_link(a.join("a/~/gone.md")).unwrap(), Path::new("x.md"));
    assert_eq!(commit_in(&a, &a.join("a"), "a", &locks), Ok(false));
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-2, FAIL-1 (B4B-52): the user moves the branch back with `git reset HEAD~1` over a pull
// that brought a note of another folder. The next pulls work.
#[test]
fn a_reset_of_the_user_over_a_pull_does_not_stop_the_pulls() {
    let (base, a, b, locks) = two_clones("reset-pull");
    b_changes_the_notes(&b, &locks);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    git(&a, &["reset", "-q", "HEAD~1"], T).unwrap();
    std::fs::write(b.join("b/new/z.md"), "# z\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b again", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(read(&a.join("b/new/z.md")), "# z\n");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-53): a mark of a pull of the sync stays from a kill, and the user runs a
// rebase that stops on a conflict. The sync leaves the rebase of the user, commits nothing, and
// says why.
#[test]
fn a_mark_of_the_sync_leaves_a_rebase_of_the_user() {
    let (base, a, b, locks) = two_clones("mark-rebase");
    rebase_halfway(&a, &b, &locks, &a);
    mark(&a, &git(&a, &["rev-parse", "origin/main"], T).unwrap(), &[]);
    let mut w = Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert!(matches!(w.state(), State::Failed(ref e) if e.contains("rebase")), "{:?}", w.state());
    assert!(a.join(".git/rebase-merge").exists(), "the rebase of the user stays");
    assert!(!git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap().contains("<<<<<<<"));
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-71): a pull stopped after its notes landed, and the user edits a landed
// note before the next interval. The edit is a change of this machine on top of the pulled text,
// not a conflict: the next interval ends the pull and commits the edit.
#[test]
fn an_edit_of_a_landed_note_is_a_change_on_top_of_the_pull() {
    let (base, a, b, locks) = two_clones("edit-landed");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    mark(&a, &git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap(), &["a/~/x.md"]);
    let x = a.join("a/~/x.md");
    std::fs::write(&x, "# x from b\nand a line of a\n").unwrap();
    let mut w = Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(read(&x), "# x from b\nand a line of a\n");
    assert_eq!(git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(), "# x from b\nand a line of a");
    assert_eq!(read(&a.join("b/new/y.md")), "# y\n");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-2, FAIL-1 (B4B-70): the user commits a backup `name~~` and a repository inside by hand,
// and a pull with a new note of the other machine makes a merge. The merge keeps both entries.
#[test]
fn a_merge_keeps_the_entries_that_the_user_committed() {
    let (base, a, b, locks) = two_clones("merge-keeps");
    std::fs::write(a.join("a/~/x.md~~"), "# a backup\n").unwrap();
    let sub = a.join("a/~/sub");
    std::fs::create_dir_all(&sub).unwrap();
    git(&sub, &["init", "-q"], T).unwrap();
    git(&sub, &["-c", "user.email=t@example.com", "-c", "user.name=t", "commit", "-q", "--allow-empty", "-m", "sub"], T).unwrap();
    git(&a, &["add", "a/~/x.md~~", "a/~/sub"], T).unwrap();
    git(&a, &["commit", "-q", "-m", "by hand"], T).unwrap();
    std::fs::write(b.join("b-note.md"), "# b\n").unwrap();
    assert_eq!(commit_in(&b, &b, "b", &locks), Ok(true));
    assert_eq!(pull_push_in(&b, &locks), State::Synced);
    assert_eq!(pull_push_in(&a, &locks), State::Synced);
    assert_eq!(git(&a, &["show", "HEAD:a/~/x.md~~"], T).unwrap(), "# a backup");
    assert!(git(&a, &["ls-tree", "HEAD", "a/~/sub"], T).unwrap().starts_with("160000"));
    assert_eq!(git(&a, &["show", "HEAD:b-note.md"], T).unwrap(), "# b");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-2, FAIL-6 (B4B-72): an ignore rule of the user (`*~`, of the templates of GitHub)
// matches the scratchpad folder `~`. Its new note is committed all the same.
#[test]
fn an_ignore_rule_of_the_user_hides_no_note() {
    let (base, a, _, locks) = two_clones("ignored");
    std::fs::write(base.join("ignore"), "*~\n").unwrap();
    git(&a, &["config", "core.excludesFile", &base.join("ignore").to_string_lossy()], T).unwrap();
    std::fs::write(a.join("a/~/new.md"), "# new\n").unwrap();
    assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
    assert!(git(&a, &["ls-files"], T).unwrap().contains("a/~/new.md"));
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-2, NOTESREP-8 (B4B-73, B4B-103): a save of the same size in the same second as the last
// commit goes into the next commit. A round counts only when both saves and both commits fall in
// one second; three rounds must count.
#[test]
fn a_save_of_the_same_size_in_the_same_second_is_committed() {
    let (base, a, _, locks) = two_clones("same-second");
    let x = a.join("a/~/x.md");
    let second = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap();
    let mut counted = 0;
    for n in 0..20 {
        std::thread::sleep(Duration::from_nanos(1_000_000_000 - u64::from(second().subsec_nanos())));
        let start = second().as_secs();
        std::fs::write(&x, format!("# first {n:02}\n")).unwrap();
        assert_eq!(commit_in(&a, &a.join("a"), "notes", &locks), Ok(true));
        std::fs::write(&x, format!("# again {n:02}\n")).unwrap();
        commit_in(&a, &a.join("a"), "notes", &locks).unwrap();
        let one_second = second().as_secs() == start;
        assert_eq!(git(&a, &["show", "HEAD:a/~/x.md"], T).unwrap(), format!("# again {n:02}"));
        counted += usize::from(one_second);
        if counted == 3 {
            break;
        }
    }
    assert_eq!(counted, 3, "three rounds in one second each");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-100): a write of a pull fails halfway. The mark names only the notes that
// hold the pulled text, so a note that did not land and that the user edits then is a conflict,
// and the remote keeps its text.
#[test]
fn a_note_that_did_not_land_is_not_taken_as_landed() {
    let (base, a, b, locks) = two_clones("half-landed");
    b_changes_the_notes(&b, &locks);
    let folder = a.join("b/new");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::set_permissions(&folder, std::os::unix::fs::PermissionsExt::from_mode(0o555)).unwrap();
    let pulled = pull_push_in(&a, &locks);
    std::fs::set_permissions(&folder, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    assert!(matches!(pulled, State::Failed(ref e) if e.contains("y.md")), "{pulled:?}");
    assert_eq!(read(&a.join("a/~/x.md")), "# x from b\n", "the note before it landed");
    std::fs::write(folder.join("y.md"), "# y of a\n").unwrap();
    let pulled = pull_push_in(&a, &locks);
    assert!(matches!(pulled, State::Conflict(ref e) if e.contains("b/new/y.md")), "{pulled:?}");
    assert_eq!(git(&base.join("remote.git"), &["show", "main:b/new/y.md"], T).unwrap(), "# y");
    let _ = std::fs::remove_dir_all(&base);
}

// FAIL-1, NOTESREP-3 (B4B-104): a stopped pull waits, and the user sets a landed note back to its
// old text. The undo is a change of this machine: it stays and goes into the next commit.
#[test]
fn an_undo_of_a_landed_note_stays() {
    let (base, a, b, locks) = two_clones("undo");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    mark(&a, &git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap(), &["a/~/x.md"]);
    let x = a.join("a/~/x.md");
    assert_eq!(read(&x), "# x\n", "the old text, after an undo of the landed one");
    let mut w = Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(read(&x), "# x\n");
    assert_eq!(git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(), "# x");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-101): a stopped pull waits, and the user edits a landed note and commits
// it by hand. The commit is a change on top of the pulled text: no conflict.
#[test]
fn a_commit_by_hand_of_a_landed_note_is_no_conflict() {
    let (base, a, b, locks) = two_clones("by-hand-landed");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    mark(&a, &git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap(), &["a/~/x.md"]);
    let x = a.join("a/~/x.md");
    std::fs::write(&x, "# x from b\nand a line of a\n").unwrap();
    git(&a, &["commit", "-q", "-m", "by hand", "--", "a/~/x.md"], T).unwrap();
    let mut w = Worker::new(a.clone(), a.join("a"), "a", base.join("sync.lock")).with_locks(locks.clone());
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(git(&base.join("remote.git"), &["show", "main:a/~/x.md"], T).unwrap(), "# x from b\nand a line of a");
    assert_eq!(read(&a.join("b/new/y.md")), "# y\n");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-3, FAIL-1 (B4B-100): the land makes the mark before its first write, and names each
// note in it only when the note holds the pulled text: after a kill, the list holds no note that
// still has its old text.
#[test]
fn the_mark_names_a_note_only_after_its_write() {
    let (base, a, b, locks) = two_clones("mark-order");
    b_changes_the_notes(&b, &locks);
    git(&a, &["fetch", "-q", "origin"], T).unwrap();
    let (head, up) = (git(&a, &["rev-parse", "HEAD"], T).unwrap(), git(&a, &["rev-parse", "FETCH_HEAD"], T).unwrap());
    let changes = diff(&a, &head, &up).unwrap();
    let pulled = [("a/~/x.md", Some("# x from b\n")), ("a/~/gone.md", None), ("b/new/y.md", Some("# y\n"))];
    let calls = std::cell::RefCell::new(Vec::new());
    let mark = |note: Option<&OsString>| {
        let now = |path: &str| std::fs::read_to_string(a.join(path)).ok();
        match note {
            None => assert_eq!(now("a/~/x.md").as_deref(), Some("# x\n"), "the mark comes before the first write"),
            Some(note) => {
                let path = note.to_string_lossy();
                let (_, text) = pulled.iter().find(|(p, _)| *p == path).unwrap();
                assert_eq!(now(&path).as_deref(), *text, "{path} holds the pulled text when the mark names it");
            }
        }
        calls.borrow_mut().push(note.cloned());
        Ok(())
    };
    let landed = land(&a, &changes, &locks, &HashSet::new(), &mark).unwrap();
    assert!(landed.iter().all(|l| *l == Landed::Wrote), "{landed:?}");
    assert_eq!(calls.borrow().len(), 4);
    assert_eq!(calls.borrow()[0], None);
    let _ = std::fs::remove_dir_all(&base);
}
