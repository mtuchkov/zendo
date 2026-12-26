//! The sync of the notes repo with real repositories of `git`: two machines and a bare remote, the
//! syncer and its worker, the locks and the label of the sync (ADR 0049, Tests: a test that starts
//! a program is in the root `tests/`).
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use std::{env, fs as std_fs, process};
use zendo::setup::sync::{
    Location, State, SyncLock, Syncer, Worker, commit_in, git, locations, prepare, pull_push_in,
};
use zendo_test_support::test_folder;
use zendo_test_support::testing;
use zendo_test_support::testing::waits;

fn sh(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

/// A bare remote and two clones: the notes repo on two machines.
fn two_machines(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let base =
        test_folder::own(env::temp_dir().join(format!("zendo-sync-{name}-{}", test_folder::tag())));
    let _ = std_fs::remove_dir_all(&base);
    std_fs::create_dir_all(&base).unwrap();
    sh(&base, &["init", "-q", "--bare", "-b", "main", "remote.git"]);
    for m in ["a", "b"] {
        sh(&base, &["clone", "-q", "remote.git", m]);
        sh(&base.join(m), &["config", "user.email", "t@example.com"]);
        sh(&base.join(m), &["config", "user.name", "t"]);
        sh(&base.join(m), &["checkout", "-q", "-B", "main"]);
    }
    (base.clone(), base.join("a"), base.join("b"))
}

#[test]
fn two_machines_sync_their_own_folders() {
    let (base, a, b) = two_machines("ok");
    let (da, db) = (a.join("a/src/x"), b.join("b/src/x"));
    for (repo, dir, m) in [(&a, &da, "a"), (&b, &db, "b")] {
        prepare(
            dir,
            &Location {
                machine: m.into(),
                path: "/h/src/x".into(),
                origin: Some("github.com/o/x".into()),
            },
        )
        .unwrap();
        std_fs::write(dir.join("idea.md"), format!("# idea from {m}\n")).unwrap();
        assert_eq!(commit_in(repo, dir, "notes", &base.join("locks")), Ok(true));
        assert_eq!(
            commit_in(repo, dir, "notes", &base.join("locks")),
            Ok(false),
            "nothing new"
        );
        assert_eq!(pull_push_in(repo, &base.join("locks")), State::Synced);
    }
    assert_eq!(pull_push_in(&a, &base.join("locks")), State::Synced);
    assert!(a.join("b/src/x/idea.md").exists(), "a got the note of b");
    let locs = locations(&a);
    assert_eq!(locs.len(), 2);
    assert!(
        locs.iter()
            .all(|(_, l)| l.origin.as_deref() == Some("github.com/o/x"))
    );
    let _ = std_fs::remove_dir_all(&base);
}

// WRITE-24, FAIL-7 (S73-3), WRITE-23 (B4B-33): the sync commits no backup `name~~` of zendo: not
// with a note, and not alone. A note whose backup waits may be half written: it goes into a commit
// only when the backup is gone.
#[test]
fn the_sync_commits_no_backup_of_zendo() {
    let (base, a, _) = two_machines("backups");
    let dir = a.join("a/src/x");
    prepare(
        &dir,
        &Location {
            machine: "a".into(),
            path: "/h/src/x".into(),
            origin: None,
        },
    )
    .unwrap();
    std_fs::write(dir.join("idea.md"), "# idea\n").unwrap();
    std_fs::write(dir.join("idea.md~~"), "# before\n").unwrap();
    assert_eq!(commit_in(&a, &dir, "notes", &base.join("locks")), Ok(true));
    std_fs::write(dir.join("other.md~~"), "# other\n").unwrap();
    assert_eq!(
        commit_in(&a, &dir, "notes", &base.join("locks")),
        Ok(false),
        "a backup alone is nothing new"
    );
    let files = || {
        String::from_utf8_lossy(
            &process::Command::new("git")
                .args(["ls-files"])
                .current_dir(&a)
                .output()
                .unwrap()
                .stdout,
        )
        .into_owned()
    };
    assert!(
        !files().contains("idea.md") && !files().contains("~~"),
        "{}",
        files()
    );
    std_fs::remove_file(dir.join("idea.md~~")).unwrap();
    assert_eq!(commit_in(&a, &dir, "notes", &base.join("locks")), Ok(true));
    assert!(
        files().contains("idea.md") && !files().contains("~~"),
        "{}",
        files()
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2, WRITE-24 (S73-10): a backup that an earlier zendo committed and that is still on the
// disk does not stop the sync: the pull with a new commit of the remote passes, no commit takes the
// backup again, and it keeps its text.
#[test]
fn a_committed_backup_does_not_stop_the_sync() {
    let (base, a, b) = two_machines("committed-backup");
    std_fs::create_dir_all(a.join("m")).unwrap();
    std_fs::write(a.join("m/x.md"), "# x\n").unwrap();
    std_fs::write(a.join("m/x.md~~"), "# old\n").unwrap();
    sh(&a, &["add", "-A", "m"]);
    sh(&a, &["commit", "-q", "-m", "an old commit with a backup"]);
    assert_eq!(pull_push_in(&a, &base.join("locks")), State::Synced);
    assert_eq!(pull_push_in(&b, &base.join("locks")), State::Synced);
    std_fs::create_dir_all(b.join("n")).unwrap();
    std_fs::write(b.join("n/y.md"), "# y\n").unwrap();
    commit_in(&b, &b.join("n"), "notes", &base.join("locks")).unwrap();
    assert_eq!(pull_push_in(&b, &base.join("locks")), State::Synced);
    std_fs::write(a.join("m/x.md"), "# x more\n").unwrap();
    std_fs::write(a.join("m/x.md~~"), "# newer\n").unwrap();
    std_fs::write(a.join("m/z.md"), "# z\n").unwrap();
    assert_eq!(
        commit_in(&a, &a.join("m"), "notes", &base.join("locks")),
        Ok(true)
    );
    assert_eq!(
        pull_push_in(&a, &base.join("locks")),
        State::Synced,
        "the pull passes"
    );
    assert!(!a.join(".git/rebase-merge").exists());
    assert_eq!(
        std_fs::read_to_string(a.join("m/x.md~~")).unwrap(),
        "# newer\n",
        "the backup keeps its text"
    );
    let shown = process::Command::new("git")
        .args(["show", "HEAD:m/x.md~~"])
        .current_dir(&a)
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&shown.stdout),
        "# old\n",
        "no commit took the new text of the backup"
    );
    let _ = std_fs::remove_dir_all(&base);
}

#[test]
fn a_new_empty_notes_repo_is_in_sync() {
    let (base, a, _) = two_machines("empty");
    assert_eq!(pull_push_in(&a, &base.join("locks")), State::Synced);
    let _ = std_fs::remove_dir_all(&base);
}

#[test]
fn a_conflict_stops_and_keeps_the_files() {
    let (base, a, b) = two_machines("conflict");
    for (repo, text) in [(&a, "from a\n"), (&b, "from b\n")] {
        std_fs::create_dir_all(repo.join("m/~")).unwrap();
        std_fs::write(repo.join("m/~/same.md"), text).unwrap();
        commit_in(repo, &repo.join("m"), "notes", &base.join("locks")).unwrap();
    }
    assert_eq!(pull_push_in(&a, &base.join("locks")), State::Synced);
    let pulled = pull_push_in(&b, &base.join("locks"));
    assert!(
        matches!(pulled, State::Conflict(ref e) if e.contains("m/~/same.md")),
        "{pulled:?}"
    );
    assert_eq!(
        std_fs::read_to_string(b.join("m/~/same.md")).unwrap(),
        "from b\n"
    );
    assert!(!b.join(".git/rebase-merge").exists() && !b.join(".git/rebase-apply").exists());
    let _ = std_fs::remove_dir_all(&base);
}

#[test]
fn syncer_commits_on_its_own_and_at_exit() {
    let (base, a, _) = two_machines("syncer");
    let dir = a.join("a/~");
    prepare(
        &dir,
        &Location {
            machine: "a".into(),
            path: "/h".into(),
            origin: None,
        },
    )
    .unwrap();
    let s = Syncer::start(
        Worker::new(a.clone(), dir.clone(), "a", base.join("notes-sync.lock"))
            .with_locks(base.join("locks")),
        Duration::from_millis(300),
    );
    std_fs::write(dir.join("one.md"), "# one\n").unwrap();
    waits::wait_until("the syncer pushes the note on its own", || {
        in_remote(&base, "a/~/one.md")
    });
    waits::wait_until("the syncer is synced", || s.state() == State::Synced);
    std_fs::write(dir.join("two.md"), "# two\n").unwrap();
    assert_eq!(s.finish(), State::Synced);
    let log = git(
        &base.join("remote.git"),
        &["log", "--format=%s", "main"],
        waits::WITHIN,
    )
    .unwrap();
    assert!(
        log.lines().count() >= 2 && log.lines().all(|l| l == "notes: a ~"),
        "{log}"
    );
    let _ = std_fs::remove_dir_all(&base);
}

/// True when the branch `main` of the remote has the file `path`.
fn in_remote(base: &Path, path: &str) -> bool {
    git(
        &base.join("remote.git"),
        &["ls-tree", "-r", "--name-only", "main"],
        waits::WITHIN,
    )
    .is_ok_and(|files| files.lines().any(|f| f == path))
}

/// True when the last commit of the repo `repo` has the file `path`.
fn committed(repo: &Path, path: &str) -> bool {
    git(
        repo,
        &["ls-tree", "-r", "--name-only", "HEAD"],
        waits::WITHIN,
    )
    .is_ok_and(|files| files.lines().any(|f| f == path))
}

/// One note in the folder of machine `a`, and a worker for that folder.
fn worker_with_a_note(name: &str) -> (PathBuf, PathBuf, Worker) {
    let (base, a, _) = two_machines(name);
    let dir = a.join("a/~");
    prepare(
        &dir,
        &Location {
            machine: "a".into(),
            path: "/h".into(),
            origin: None,
        },
    )
    .unwrap();
    std_fs::write(dir.join("one.md"), "# one\n").unwrap();
    let w = Worker::new(a.clone(), dir, "a", base.join("notes-sync.lock"))
        .with_locks(base.join("locks"));
    (base, a, w)
}

// NOTESREP-8, NOTESREP-15: at exit, a lock that stays busy gives a clear message and no git error.
#[test]
fn exit_with_a_busy_lock_says_who_syncs() {
    let (base, _, w) = worker_with_a_note("exitbusy");
    let _other = SyncLock::try_take(&base.join("notes-sync.lock"), "/h/src/other").unwrap();
    let s = w.last(Duration::from_millis(200));
    assert!(
        matches!(&s, State::Busy(h) if h.contains("/h/src/other")),
        "{s:?}"
    );
    assert!(s.label().is_some_and(|l| l.contains("/h/src/other")));
    let _ = std_fs::remove_dir_all(&base);
}

// FILES-27, ADR 0009: an output larger than the pipe buffer (64 KB on Linux) comes back whole and
// at once, not after the time limit as an error.
#[test]
fn a_large_output_does_not_hang_git() {
    let base =
        test_folder::own(env::temp_dir().join(format!("zendo-sync-large-{}", test_folder::tag())));
    let _ = std_fs::remove_dir_all(&base);
    std_fs::create_dir_all(&base).unwrap();
    sh(&base, &["init", "-q"]);
    let big = "a line of a large file\n".repeat(20_000);
    std_fs::write(base.join("big.txt"), &big).unwrap();
    let limit = waits::WITHIN;
    let hash = git(&base, &["hash-object", "-w", "big.txt"], limit).unwrap();
    // The bound on the time of git: the first of three runs within it counts.
    testing::within_three_runs_now(|| {
        let start = Instant::now();
        let out = git(&base, &["cat-file", "-p", &hash], limit);
        let took = start.elapsed();
        assert_eq!(out.map(|o| o.len()), Ok(big.trim().len()));
        testing::over("git with a large output", took, Duration::from_secs(2))
    });
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-17, ASYNC-1 (8.5): the sync tells the label of its state by itself when it changes, so
// the loop asks for no news: a repo with no remote says that it stays local, once.
#[test]
fn the_sync_tells_its_label_when_it_changes() {
    let (base, a, w) = worker_with_a_note("label");
    sh(&a, &["remote", "remove", "origin"]);
    let s = Syncer::start(w, Duration::from_millis(200));
    let labels = Arc::new(Mutex::new(Vec::new()));
    let heard = Arc::clone(&labels);
    s.tell(Box::new(move |label| heard.lock().unwrap().push(label)));
    waits::wait_until("the first commit of the syncer", || {
        committed(&a, "a/~/one.md")
    });
    // A second commit comes to the same state: no new label. The end of the syncer waits for the
    // interval that committed it, and its new state.
    std_fs::write(a.join("a/~/two.md"), "# two\n").unwrap();
    waits::wait_until("the second commit of the syncer", || {
        committed(&a, "a/~/two.md")
    });
    assert_eq!(s.finish(), State::Local);
    assert_eq!(
        *labels.lock().unwrap(),
        [Some("notes: no remote, local only".to_string())]
    );
    let _ = std_fs::remove_dir_all(&base);
}
