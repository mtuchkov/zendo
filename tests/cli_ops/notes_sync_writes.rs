//! The commit of the sync beside the writes of zendo, each test with its notes repo of `git` and
//! its lock files in a folder of its own (ADR 0049, Tests: a test that starts a program is in the
//! root `tests/`).
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::{fs as std_fs, thread};
use zendo::atomic;
use zendo::atomic::{Step, disk};
use zendo::setup::sync::{commit_in, git};
use zendo_test_support::test_folder;
use zendo_test_support::testing::waits;

/// A notes repo with a folder `a/~` and the folder of the lock files of the test `name`; an
/// earlier run of the test leaves nothing. The config of the repo names the author and signs
/// nothing, whatever the config of the user says.
fn notes_repo(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let base = test_folder::temp(&format!("zendo-sync-git-{name}"));
    let _ = std_fs::remove_dir_all(&base);
    let (repo, locks) = (base.join("notes"), base.join("locks"));
    std_fs::create_dir_all(repo.join("a/~")).unwrap();
    let t = waits::WITHIN;
    git(&repo, &["init", "-q", "-b", "main"], t).unwrap();
    for (key, value) in [
        ("user.email", "t@example.com"),
        ("user.name", "t"),
        ("commit.gpgsign", "false"),
    ] {
        git(&repo, &["config", key, value], t).unwrap();
    }
    (base, repo, locks)
}

/// The text of `path` in the last commit.
fn committed(repo: &Path, path: &str) -> String {
    let shown = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["show", &format!("HEAD:{path}")])
        .output()
        .unwrap();
    String::from_utf8_lossy(&shown.stdout).into_owned()
}

// NOTESREP-2, WRITE-17, FAIL-1 (B4B-1): a write in place has truncated the note and writes its
// new text when the sync commits. The commit waits for the write and takes the whole new text,
// never the empty note. The write goes on when the commit waits for its lock.
#[test]
fn the_sync_commits_no_note_that_a_write_holds_halfway() {
    let (base, repo, locks) = notes_repo("halfway");
    let note = repo.join("a/~/idea.md");
    std_fs::write(&note, "# old\n").unwrap();
    assert_eq!(commit_in(&repo, &repo.join("a"), "notes", &locks), Ok(true));
    let new = "# new\n".repeat(2000);
    let (truncated, heard) = mpsc::channel();
    let (go, gate) = mpsc::channel::<()>();
    let writer = {
        let (locks, note, new) = (locks.clone(), note.clone(), new.clone());
        thread::spawn(move || {
            let locked = atomic::lock(&locks, &note).unwrap();
            let old = locked.read().unwrap();
            let slow = |step: Step| match step {
                Step::Put(path, content) => {
                    let mut file = OpenOptions::new().write(true).truncate(true).open(path)?;
                    truncated.send(()).unwrap();
                    let _ = gate.recv();
                    file.write_all(content).and_then(|()| file.sync_all())
                }
                other => disk(other),
            };
            locked.write_with(old.as_deref(), new.as_bytes(), &slow)
        })
    };
    heard.recv().unwrap();
    // Each pause of the lock of the platform is a step of the test (ADR 0049).
    atomic::pause_by(waits::paused_by_test);
    let commit = {
        let (repo, locks) = (repo.clone(), locks.clone());
        waits::stepped(move || commit_in(&repo, &repo.join("a"), "notes", &locks))
    };
    commit.paused("the commit waits for the lock of the write");
    drop(go);
    writer.join().unwrap().unwrap();
    let made = commit.end();
    assert_eq!(made, Ok(true));
    let got = committed(&repo, "a/~/idea.md");
    assert!(
        got == new,
        "the commit has {} bytes of the {} of the new text",
        got.len(),
        new.len()
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2, WRITE-17 (B4B-1): a note whose write holds its lock longer than the sync waits
// stays out of this commit, and the other notes go; the next interval commits it.
#[test]
fn a_note_that_a_long_write_holds_waits_for_the_next_interval() {
    let (base, repo, locks) = notes_repo("long-write");
    let (dir, note) = (repo.join("a"), repo.join("a/~/idea.md"));
    std_fs::write(&note, "# idea\n").unwrap();
    std_fs::write(repo.join("a/~/other.md"), "# other\n").unwrap();
    let held = atomic::lock(&locks, &note).unwrap();
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    assert_eq!(committed(&repo, "a/~/other.md"), "# other\n");
    assert_eq!(
        committed(&repo, "a/~/idea.md"),
        "",
        "the held note is not in the commit"
    );
    drop(held);
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    assert_eq!(committed(&repo, "a/~/idea.md"), "# idea\n");
    let _ = std_fs::remove_dir_all(&base);
}
