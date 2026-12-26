//! The names and the folders of the notes repo, and the steps of the worker: a failure that clears,
//! which reaches its state through `Worker::set`, which only the unit tests reach, and the steps
//! that `Worker::step` takes, which the check of the steps of the driver refuses in the root
//! `tests/` (MODEL-3). The other tests of the sync with real repositories of `git` are in the root
//! `tests/cli_ops/notes_sync.rs` (ADR 0049).
use super::{
    Command, Location, Path, PathBuf, State, Stdio, SyncLock, Worker, clean_name, git,
    location_dir, normalize_origin, prepare,
};
#[cfg(unix)]
use std::os::unix::fs as unix_fs;
use std::{env, fs as std_fs};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

#[test]
fn origins_from_every_url_form_match() {
    for u in [
        "git@github.com:Mtuchkov/zendo.git",
        "https://github.com/mtuchkov/zendo",
        "ssh://git@github.com/mtuchkov/zendo.git",
        "https://github.com/mtuchkov/zendo.git/",
    ] {
        assert_eq!(normalize_origin(u), "github.com/mtuchkov/zendo", "{u}");
    }
}

#[test]
fn location_is_machine_then_path_from_home() {
    let repo = Path::new("/n");
    let home = Some(Path::new("/Users/m"));
    assert_eq!(
        location_dir(repo, "mbp", Path::new("/Users/m/src/zendo"), home),
        Path::new("/n/mbp/src/zendo")
    );
    assert_eq!(
        location_dir(repo, "mbp", Path::new("/Users/m"), home),
        Path::new("/n/mbp/~")
    );
    assert_eq!(
        location_dir(repo, "mbp", Path::new("/opt/work"), home),
        Path::new("/n/mbp/_/opt/work")
    );
    assert_eq!(
        clean_name("Mikhails-MacBook-Pro.local"),
        "mikhails-macbook-pro"
    );
    assert_eq!(clean_name("  "), "machine");
}

// NOTESREP-1: a home behind a symlink (as /var → /private/var on macOS) is still the home, so a
// repository under it keeps its folder of this machine and root.
#[cfg(unix)]
#[test]
fn a_home_behind_a_symlink_is_still_the_home() {
    let base =
        test_folder::own(env::temp_dir().join(format!("zendo-sync-link-{}", test_folder::tag())));
    let _ = std_fs::remove_dir_all(&base);
    std_fs::create_dir_all(base.join("real/src/proj")).unwrap();
    unix_fs::symlink(base.join("real"), base.join("home")).unwrap();
    let root = base.join("real/src/proj").canonicalize().unwrap();
    let got = location_dir(Path::new("/n"), "m1", &root, Some(&base.join("home")));
    assert_eq!(got, Path::new("/n/m1/src/proj"));
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-17: a failure goes from the status at the next commit that works, also when there is
// nothing new to commit.
#[test]
fn a_failure_clears_without_a_new_note() {
    let (base, _, mut w) = worker_with_a_note("clear");
    w.step();
    w.set(State::Failed(
        "fatal: Unable to create '.git/index.lock': File exists.".into(),
    ));
    w.step();
    assert_eq!(w.state(), State::Synced);
    let _ = std_fs::remove_dir_all(&base);
}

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

// NOTESREP-15: while another zendo holds the sync lock, the interval passes without a commit and
// without an error; the next free interval syncs.
#[test]
fn a_busy_lock_skips_the_interval_without_an_error() {
    let (base, _, mut w) = worker_with_a_note("busy");
    let other = SyncLock::try_take(&base.join("notes-sync.lock"), "other").unwrap();
    w.step();
    assert_eq!(w.state(), State::Starting);
    assert_eq!(pushed(&base), 0);
    drop(other);
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(pushed(&base), 1);
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-16, NOTESREP-17: an index.lock of another git shows only after three failures in a row,
// and the problem goes from the status with the next commit that works.
#[test]
fn index_lock_shows_after_three_failures_and_then_clears() {
    let (base, a, mut w) = worker_with_a_note("index");
    w.step();
    assert_eq!(w.state(), State::Synced);
    std_fs::write(a.join("a/~/two.md"), "# two\n").unwrap();
    std_fs::write(a.join(".git/index.lock"), "").unwrap();
    w.step();
    w.step();
    assert_eq!(w.state(), State::Synced, "two failures stay quiet");
    w.step();
    assert!(
        matches!(w.state(), State::Failed(ref e) if e.contains("index.lock")),
        "{:?}",
        w.state()
    );
    std_fs::remove_file(a.join(".git/index.lock")).unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    assert_eq!(pushed(&base), 2);
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-19, FAIL-4: zendo starts without the network and with every note pushed. When the network
// comes back, the next interval removes "offline" from the status, also with nothing to push.
#[test]
fn offline_clears_when_the_network_comes_back() {
    let (base, a, mut w) = worker_with_a_note("online");
    w.step();
    assert_eq!(w.state(), State::Synced);
    let mut w = Worker::new(a.clone(), a.join("a/~"), "a", base.join("notes-sync.lock"))
        .with_locks(base.join("locks"));
    std_fs::rename(base.join("remote.git"), base.join("away.git")).unwrap();
    w.step();
    assert!(matches!(w.state(), State::Offline(_)), "{:?}", w.state());
    std_fs::rename(base.join("away.git"), base.join("remote.git")).unwrap();
    w.step();
    assert_eq!(w.state(), State::Synced);
    let _ = std_fs::remove_dir_all(&base);
}

fn pushed(base: &Path) -> usize {
    git(
        &base.join("remote.git"),
        &["log", "--format=%s", "main"],
        waits::WITHIN,
    )
    .map_or(0, |l| l.lines().count())
}
