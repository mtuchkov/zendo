//! The commit of the sync beside the writes of zendo, each test with its notes repo and its lock
//! files in a folder of its own.
use super::*;
use crate::atomic::{Step, disk};
use std::io::Write;

/// A notes repo with a folder `a/~` and the folder of the lock files of the test `name`; an
/// earlier run of the test leaves nothing. The config of the repo names the author and signs
/// nothing, whatever the config of the user says.
fn notes_repo(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let base = crate::runtime::test_folder::temp(&format!("zendo-sync-git-{name}"));
    let _ = std::fs::remove_dir_all(&base);
    let (repo, locks) = (base.join("notes"), base.join("locks"));
    std::fs::create_dir_all(repo.join("a/~")).unwrap();
    let t = Duration::from_secs(10);
    git(&repo, &["init", "-q", "-b", "main"], t).unwrap();
    for (key, value) in [("user.email", "t@example.com"), ("user.name", "t"), ("commit.gpgsign", "false")] {
        git(&repo, &["config", key, value], t).unwrap();
    }
    (base, repo, locks)
}

/// The text of `path` in the last commit.
fn committed(repo: &Path, path: &str) -> String {
    let shown = Command::new("git").arg("-C").arg(repo).args(["show", &format!("HEAD:{path}")]).output().unwrap();
    String::from_utf8_lossy(&shown.stdout).into_owned()
}

// NOTESREP-2, WRITE-17, FAIL-1 (B4B-1): a write in place has truncated the note and writes its
// new text when the sync commits. The commit waits for the write and takes the whole new text,
// never the empty note.
#[test]
fn the_sync_commits_no_note_that_a_write_holds_halfway() {
    let (base, repo, locks) = notes_repo("halfway");
    let note = repo.join("a/~/idea.md");
    std::fs::write(&note, "# old\n").unwrap();
    assert_eq!(commit_in(&repo, &repo.join("a"), "notes", &locks), Ok(true));
    let new = "# new\n".repeat(2000);
    let (truncated, heard) = std::sync::mpsc::channel();
    let writer = {
        let (locks, note, new) = (locks.clone(), note.clone(), new.clone());
        std::thread::spawn(move || {
            let locked = crate::atomic::lock(&locks, &note).unwrap();
            let old = locked.read().unwrap();
            let slow = |step: Step| match step {
                Step::Put(path, content) => {
                    let mut file = std::fs::OpenOptions::new().write(true).truncate(true).open(path)?;
                    truncated.send(()).unwrap();
                    std::thread::sleep(Duration::from_millis(300));
                    file.write_all(content).and_then(|()| file.sync_all())
                }
                other => disk(other),
            };
            locked.write_with(old.as_deref(), new.as_bytes(), &slow)
        })
    };
    heard.recv().unwrap();
    let made = commit_in(&repo, &repo.join("a"), "notes", &locks);
    writer.join().unwrap().unwrap();
    assert_eq!(made, Ok(true));
    let got = committed(&repo, "a/~/idea.md");
    assert!(got == new, "the commit has {} bytes of the {} of the new text", got.len(), new.len());
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-2, WRITE-17 (B4B-1): a note whose write holds its lock longer than the sync waits
// stays out of this commit, and the other notes go; the next interval commits it.
#[test]
fn a_note_that_a_long_write_holds_waits_for_the_next_interval() {
    let (base, repo, locks) = notes_repo("long-write");
    let (dir, note) = (repo.join("a"), repo.join("a/~/idea.md"));
    std::fs::write(&note, "# idea\n").unwrap();
    std::fs::write(repo.join("a/~/other.md"), "# other\n").unwrap();
    let held = crate::atomic::lock(&locks, &note).unwrap();
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    assert_eq!(committed(&repo, "a/~/other.md"), "# other\n");
    assert_eq!(committed(&repo, "a/~/idea.md"), "", "the held note is not in the commit");
    drop(held);
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    assert_eq!(committed(&repo, "a/~/idea.md"), "# idea\n");
    let _ = std::fs::remove_dir_all(&base);
}

// NOTESREP-2 (B4B-1): the sync commits a note by its name as it is: a name with a space at its
// start or with the signs of a pattern, a deleted note, and a note in a new folder.
#[test]
fn the_sync_takes_each_name_as_it_is() {
    let (base, repo, locks) = notes_repo("names");
    let dir = repo.join("a");
    for name in [" lead.md", "a*b.md", "[x].md", "gone.md"] {
        std::fs::write(dir.join("~").join(name), name).unwrap();
    }
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    std::fs::remove_file(dir.join("~/gone.md")).unwrap();
    std::fs::create_dir_all(dir.join("~/new/deep")).unwrap();
    std::fs::write(dir.join("~/new/deep/n.md"), "n").unwrap();
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    let files = git(&repo, &["ls-files"], Duration::from_secs(5)).unwrap();
    assert_eq!(files.lines().collect::<Vec<_>>(), ["a/~/ lead.md", "a/~/[x].md", "a/~/a*b.md", "a/~/new/deep/n.md"], "{files}");
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(false), "nothing new");
    let _ = std::fs::remove_dir_all(&base);
}
