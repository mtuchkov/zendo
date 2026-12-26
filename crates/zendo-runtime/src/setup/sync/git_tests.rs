//! The commit of the sync beside the writes of zendo, each test with its notes repo and its lock
//! files in a folder of its own.
use super::{Command, Duration, OsStr, Path, Stdio, git, run, with_env};
use crate::atomic;
use crate::atomic::{Step, disk};
use crate::setup::sync::stage::commit_in;
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs as unix_fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::process;
use std::process::Child;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread::JoinHandle;
use std::{fs as std_fs, iter, str, thread};
use zendo_test_support::test_folder;
use zendo_test_support::testing;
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

/// A hook `pre-commit` of the notes repo, in the folder `hooks` of `base`, that tells that it runs
/// and waits while its gate, a file, is there: it ends when the test removes the gate, and it
/// never ends within a time limit of the test. A hook that the test never frees ends by itself
/// after twice `WITHIN`. Gives the file that tells that it runs, and the gate.
fn waiting_hook(base: &Path, repo: &Path) -> (PathBuf, PathBuf) {
    let hooks = base.join("hooks");
    std_fs::create_dir_all(&hooks).unwrap();
    let (runs, gate) = (base.join("hook-runs"), base.join("hook-gate"));
    std_fs::write(&gate, "").unwrap();
    let looks = 2 * waits::WITHIN.as_millis() / 50;
    let wait = format!(
        "n=0; while [ -e '{}' ] && [ $n -lt {looks} ]; do sleep 0.05; n=$((n+1)); done",
        gate.display()
    );
    std_fs::write(
        hooks.join("pre-commit"),
        format!("#!/bin/sh\n: > '{}'\n{wait}\n", runs.display()),
    )
    .unwrap();
    std_fs::set_permissions(hooks.join("pre-commit"), PermissionsExt::from_mode(0o755)).unwrap();
    git(
        repo,
        &["config", "core.hooksPath", &hooks.to_string_lossy()],
        waits::WITHIN,
    )
    .unwrap();
    (runs, gate)
}

/// Each hook that waits at the gate goes on, and ends: one that started early, late, or that
/// a git that zendo ended left behind.
fn end_hook((_, gate): &(PathBuf, PathBuf)) {
    let _ = std_fs::remove_file(gate);
}

/// zendo's own `commit -a` in `repo`, which zendo ends at its limit of 700 ms while the waiting
/// hook `hook` runs: what the git gave. No lock of the index is there before it. The limit is a
/// time: a git that the machine did not bring to its hook within it runs again, at most three
/// runs (AGENTS.md, Tests); the lock of the index that such a git left, and its record, go first.
fn commit_ended_in_its_hook(
    repo: &Path,
    (runs, _): &(PathBuf, PathBuf),
) -> Result<Vec<u8>, String> {
    let lock = repo.join(".git/index.lock");
    assert!(
        !lock.exists(),
        "a lock of the index is there before the commit"
    );
    let mut ended = None;
    testing::within_three_runs_now(|| {
        if ended.is_some() {
            let _ = std_fs::remove_file(&lock);
            let _ = std_fs::remove_file(repo.join(".git/zendo/killed-lock"));
        }
        let tried = run(
            repo,
            &["commit", "-q", "-a", "-m", "slow"],
            Duration::from_millis(700),
        );
        let told = format!("the git ended before its hook ran: {tried:?}");
        ended = Some(tried);
        runs.exists().then_some(()).ok_or(told)
    });
    ended.expect("a run of the commit")
}

/// zendo's fetch from `origin` of `repo` on a thread, which zendo ends at its limit of 1.5 s while
/// the remote waits, as `fetches` tells; and the commit of the user with `editor`, which holds the
/// lock of the index while its editor waits, as `edits` tells. Given when both run, and the fetch
/// still runs when the editor does. The limit is a time: a fetch that the machine did not bring
/// to the remote, or that ended before the editor ran, runs again with a new commit of the user,
/// at most three runs (AGENTS.md, Tests).
fn fetch_held_while_the_user_commits(
    repo: &Path,
    (fetches, edits): (&Path, &Path),
    editor: &Path,
) -> (JoinHandle<Result<Vec<u8>, String>>, Child) {
    let mut held = None;
    testing::within_three_runs_now(|| {
        // A remote or an editor of a run before can tell late that it ran.
        let _ = (std_fs::remove_file(fetches), std_fs::remove_file(edits));
        let theirs = repo.to_path_buf();
        let fetch = thread::spawn(move || {
            run(
                &theirs,
                &["fetch", "-q", "origin"],
                Duration::from_millis(1500),
            )
        });
        waits::wait_until("the fetch of zendo runs at the remote, or ends", || {
            fetches.exists() || fetch.is_finished()
        });
        if !fetches.exists() {
            return Err(format!(
                "the fetch ended before the remote ran: {:?}",
                fetch.join()
            ));
        }
        let mut user = Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["commit", "-q", "-a"])
            .env("GIT_EDITOR", editor)
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        waits::wait_until("the commit of the user waits for its editor", || {
            edits.exists()
        });
        if fetch.is_finished() {
            // The commit of the user ends with no commit, and leaves the lock of the index.
            let _ = user.kill();
            let _ = user.wait();
            drop(user);
            let _ = std_fs::remove_file(repo.join(".git/index.lock"));
            return Err(format!(
                "the fetch ended before the editor of the user ran: {:?}",
                fetch.join()
            ));
        }
        held = Some((fetch, user));
        Ok(())
    });
    held.expect("a fetch that runs while the user commits")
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

// NOTESREP-2 (B4B-1): the sync commits a note by its name as it is: a name with a space at its
// start or with the signs of a pattern, a deleted note, and a note in a new folder.
#[test]
fn the_sync_takes_each_name_as_it_is() {
    let (base, repo, locks) = notes_repo("names");
    let dir = repo.join("a");
    for name in [" lead.md", "a*b.md", "[x].md", "gone.md"] {
        std_fs::write(dir.join("~").join(name), name).unwrap();
    }
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    std_fs::remove_file(dir.join("~/gone.md")).unwrap();
    std_fs::create_dir_all(dir.join("~/new/deep")).unwrap();
    std_fs::write(dir.join("~/new/deep/n.md"), "n").unwrap();
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    let files = git(&repo, &["ls-files"], waits::WITHIN).unwrap();
    assert_eq!(
        files.lines().collect::<Vec<_>>(),
        [
            "a/~/ lead.md",
            "a/~/[x].md",
            "a/~/a*b.md",
            "a/~/new/deep/n.md"
        ],
        "{files}"
    );
    assert_eq!(
        commit_in(&repo, &dir, "notes", &locks),
        Ok(false),
        "nothing new"
    );
    let _ = std_fs::remove_dir_all(&base);
}

/// The ids of the commits of `repo`, the newest first.
fn commits(repo: &Path) -> Vec<String> {
    git(repo, &["rev-list", "HEAD"], waits::WITHIN)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect()
}

/// The bytes of `path` in the commit `id`.
fn blob(repo: &Path, id: &str, path: &str) -> Vec<u8> {
    Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["cat-file", "blob", &format!("{id}:{path}")])
        .output()
        .unwrap()
        .stdout
}

/// The text of the note of 1 MB that the write `n` writes: its number on the first line, so no two
/// writes write the same text.
fn big_text(n: usize) -> Vec<u8> {
    let fill: &[u8] = if n.is_multiple_of(2) { b"a" } else { b"bc\n" };
    let mut text = format!("{n:08}\n").into_bytes();
    text.extend(fill.repeat((1 << 20) / fill.len()));
    text
}

/// Whether `blob` is one whole text that a write of `big_text` wrote.
fn whole_big_text(blob: &[u8]) -> bool {
    let n = str::from_utf8(&blob[..blob.len().min(8)])
        .ok()
        .and_then(|s| s.parse().ok());
    n.is_some_and(|n| big_text(n) == blob)
}

// NOTESREP-2, NOTESREP-16, WRITE-17, FAIL-1 (B4B-1): a write in place rewrites a note of 1 MB
// again and again, 10 ms after the last write, while the sync commits in a loop until it made 25
// commits, about the rounds of the five seconds that the loop ran before. No git dies by a signal
// or meets the write halfway, each commit holds one whole text of the note, and no
// `.git/index.lock` stays. Each write writes a text of its own, so while each write works and
// holds its lock shorter than the tries of the sync (about 1 s), at most two runs in a row commit
// nothing, however many writes come between two runs: 100 runs give at least 34 commits.
#[test]
fn the_sync_never_meets_a_write_in_place_of_a_large_note() {
    let (base, repo, locks) = notes_repo("in-place-loop");
    let (dir, note) = (repo.join("a"), repo.join("a/~/big.md"));
    std_fs::write(&note, big_text(0)).unwrap();
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    let stop = Arc::new(AtomicBool::new(false));
    let written = Arc::new(AtomicUsize::new(0));
    let writer = {
        let (locks, note, stop, written) =
            (locks.clone(), note.clone(), stop.clone(), written.clone());
        let write = move |n: usize| {
            thread::sleep(Duration::from_millis(10));
            let done = atomic::in_place(&locks, &note, big_text(n + 1));
            written.fetch_add(1, Ordering::Relaxed);
            done
        };
        thread::spawn(move || {
            (0..)
                .take_while(|_| !stop.load(Ordering::Relaxed))
                .map(write)
                .filter(Result::is_err)
                .count()
        })
    };
    // Each run starts on a count above the count that the last run started on. The count of a
    // write comes after its text, so a run can commit a text whose count comes only later: the
    // next run can start on the count of an older write, the run after it on that late count, and
    // both commit nothing. The run after them waits for the count of a newer write, a text that no
    // commit holds. At most 100 runs.
    let mut runs: Vec<Result<bool, String>> = Vec::new();
    let mut seen = written.load(Ordering::Relaxed);
    while runs.iter().filter(|run| **run == Ok(true)).count() < 25 {
        assert!(
            runs.len() < 100,
            "25 commits of the sync beside the writes: {} runs, the last {:?}",
            runs.len(),
            runs.last()
        );
        waits::wait_until("a new write of the note", || {
            written.load(Ordering::Relaxed) > seen
        });
        seen = written.load(Ordering::Relaxed);
        runs.push(commit_in(&repo, &dir, "notes", &locks));
    }
    stop.store(true, Ordering::Relaxed);
    assert_eq!(writer.join().unwrap(), 0, "each write works");
    let failed: Vec<&String> = runs.iter().filter_map(|r| r.as_ref().err()).collect();
    assert!(
        failed.is_empty(),
        "{} of {} runs failed: {failed:?}",
        failed.len(),
        runs.len()
    );
    assert!(
        !repo.join(".git/index.lock").exists(),
        "no index.lock stays"
    );
    let ids = commits(&repo);
    assert!(
        ids.len() > 25,
        "the sync commits beside the writes: {} commits",
        ids.len()
    );
    let whole = ids
        .iter()
        .filter(|id| whole_big_text(&blob(&repo, id, "a/~/big.md")))
        .count();
    assert_eq!(whole, ids.len(), "each commit holds a whole text");
    let _ = std_fs::remove_dir_all(&base);
}

// WRITE-17, NOTESREP-2, FAIL-6 (B4B-10): the hook of the commit of the user waits, and a save of
// the changed note comes while it waits. The save works: the sync holds no lock while git commits.
#[test]
fn a_slow_hook_of_the_commit_does_not_stop_a_save() {
    let (base, repo, locks) = notes_repo("slow-hook");
    let (dir, note) = (repo.join("a"), repo.join("a/~/idea.md"));
    std_fs::write(&note, "# old\n").unwrap();
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    let hook = waiting_hook(&base, &repo);
    std_fs::write(&note, "# changed\n").unwrap();
    let sync = {
        let (repo, dir, locks) = (repo.clone(), dir.clone(), locks.clone());
        thread::spawn(move || commit_in(&repo, &dir, "notes", &locks))
    };
    waits::wait_until("the hook of the commit runs", || hook.0.exists());
    let saved = atomic::in_place(&locks, &note, "# saved\n");
    end_hook(&hook);
    assert_eq!(sync.join().unwrap(), Ok(true));
    assert!(saved.is_ok(), "the save works: {saved:?}");
    assert_eq!(std_fs::read_to_string(&note).unwrap(), "# saved\n");
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2, NOTESREP-8, FAIL-1 (B4B-11): a new note goes away while the sync waits for a note
// that a write holds. The sync works, and no commit has the note that went away.
#[test]
fn a_new_note_that_goes_away_during_the_sync_does_not_fail_it() {
    let (base, repo, locks) = notes_repo("gone");
    let dir = repo.join("a");
    std_fs::write(repo.join("a/~/keep.md"), "# keep\n").unwrap();
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    let (new, busy) = (repo.join("a/~/0-new.md"), repo.join("a/~/1-busy.md"));
    std_fs::write(&new, "# new\n").unwrap();
    std_fs::write(&busy, "# busy\n").unwrap();
    let held = atomic::lock(&locks, &busy).unwrap();
    // Each pause of the lock of the platform is a step of the test (ADR 0049).
    atomic::pause_by(waits::paused_by_test);
    let sync = {
        let (repo, dir, locks) = (repo.clone(), dir.clone(), locks.clone());
        waits::stepped(move || commit_in(&repo, &dir, "notes", &locks))
    };
    sync.paused("the sync waits for the note that the write holds");
    std_fs::remove_file(new).unwrap();
    let made = sync.end();
    drop(held);
    assert!(made.is_ok(), "{made:?}");
    let files = git(&repo, &["ls-files"], waits::WITHIN).unwrap();
    assert!(!files.contains("0-new.md"), "{files}");
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2 (B4B-12): the changed paths together are longer than the arguments of a program may
// be (`ARG_MAX`, 2 MB on Linux, 1 MB on macOS). The sync commits them all. Each path stays below
// the longest path of macOS, 1024 bytes.
#[test]
fn many_long_names_do_not_stop_the_sync() {
    let (base, repo, locks) = notes_repo("long-names");
    let dir = repo.join("a");
    let deep: PathBuf = ["d", "e", "f"].iter().map(|c| c.repeat(200)).collect();
    let folder = repo.join("a/~").join(deep);
    std_fs::create_dir_all(&folder).unwrap();
    let names: Vec<String> = (0..3000)
        .map(|n| format!("{n:04}-{}.md", "n".repeat(150)))
        .collect();
    names
        .iter()
        .for_each(|name| std_fs::write(folder.join(name), name).unwrap());
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    let files = git(&repo, &["ls-files"], waits::WITHIN).unwrap();
    assert_eq!(files.lines().count(), names.len());
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-2, NOTESREP-17: a folder with no note yet, also before the first commit, is nothing to
// commit, not a failure.
#[test]
fn an_empty_folder_is_nothing_to_commit() {
    let (base, repo, locks) = notes_repo("empty-folder");
    assert_eq!(
        commit_in(&repo, &repo.join("a"), "notes", &locks),
        Ok(false)
    );
    std_fs::write(repo.join("a/~/n.md"), "n").unwrap();
    std_fs::create_dir_all(repo.join("b")).unwrap();
    assert_eq!(commit_in(&repo, &repo.join("a"), "notes", &locks), Ok(true));
    assert_eq!(
        commit_in(&repo, &repo.join("b"), "notes", &locks),
        Ok(false)
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-20, NOTESREP-16, NOTESREP-18 (answer of the user of 2026-12-08 on B4B-1): zendo ends its own git at
// the time limit while a hook runs, and the git leaves `.git/index.lock`. The next interval removes
// that lock and commits.
// The lock goes only where zendo sees the processes of the system in `/proc`: on macOS it stays
// (B4B-210, `with_no_processes_to_see_the_lock_stays_and_the_status_names_it`).
#[cfg(target_os = "linux")]
#[test]
fn the_lock_of_a_git_that_zendo_ends_goes_at_the_next_interval() {
    let (base, repo, locks) = notes_repo("killed-lock");
    let dir = repo.join("a");
    std_fs::write(repo.join("a/~/n.md"), "# n\n").unwrap();
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    let hook = waiting_hook(&base, &repo);
    std_fs::write(repo.join("a/~/n.md"), "# n by hand\n").unwrap();
    // `commit -a` holds the lock of the index while its hook runs.
    let ended = commit_ended_in_its_hook(&repo, &hook);
    end_hook(&hook);
    assert!(
        ended.as_ref().is_err_and(|e| e.contains("took more than")),
        "{ended:?}"
    );
    assert!(
        repo.join(".git/index.lock").exists(),
        "the git that zendo ended left its lock"
    );
    git(
        &repo,
        &["config", "--unset", "core.hooksPath"],
        waits::WITHIN,
    )
    .unwrap();
    std_fs::write(repo.join("a/~/n.md"), "# n again\n").unwrap();
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    assert!(!repo.join(".git/index.lock").exists());
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-21, NOTESREP-16, NOTESREP-18: a lock of the index that zendo did not cause stays, and the commit
// says why it fails.
#[test]
fn a_lock_that_zendo_did_not_make_stays() {
    let (base, repo, locks) = notes_repo("foreign-lock");
    std_fs::write(repo.join("a/~/n.md"), "# n\n").unwrap();
    std_fs::write(repo.join(".git/index.lock"), "").unwrap();
    let made = commit_in(&repo, &repo.join("a"), "notes", &locks);
    assert!(
        made.as_ref().is_err_and(|e| e.contains("index.lock")),
        "{made:?}"
    );
    assert!(
        repo.join(".git/index.lock").exists(),
        "the lock of another program stays"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-21, NOTESREP-16, NOTESREP-18, FAIL-1 (B4B-201): zendo ends its fetch at the time limit while a git of
// the user holds the lock of the index (a commit that waits for its editor). The fetch takes no
// lock of the index, so the lock is not zendo's: it stays, the commit says why, and the commit of
// the user ends as the user wants.
#[test]
fn the_lock_of_a_git_of_the_user_stays_when_zendo_ends_its_fetch() {
    let (base, repo, locks) = notes_repo("user-lock");
    let dir = repo.join("a");
    std_fs::write(repo.join("a/~/n.md"), "# n\n").unwrap();
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    git(
        &base,
        &["init", "-q", "--bare", "remote.git"],
        waits::WITHIN,
    )
    .unwrap();
    git(
        &repo,
        &[
            "remote",
            "add",
            "origin",
            &base.join("remote.git").to_string_lossy(),
        ],
        waits::WITHIN,
    )
    .unwrap();
    // The remote answers no fetch: it tells that it runs and reads until the fetch ends.
    let (fetches, edits) = (base.join("fetch-runs"), base.join("editor-runs"));
    git(
        &repo,
        &[
            "config",
            "remote.origin.uploadpack",
            &format!(": > '{}'; read x; git-upload-pack", fetches.display()),
        ],
        waits::WITHIN,
    )
    .unwrap();
    // The editor of the user tells that it runs and waits for its input, which the test ends.
    let editor = base.join("editor.sh");
    std_fs::write(
        &editor,
        format!(
            "#!/bin/sh\n: > '{}'\nread x\necho by the user > \"$1\"\n",
            edits.display()
        ),
    )
    .unwrap();
    std_fs::set_permissions(&editor, PermissionsExt::from_mode(0o755)).unwrap();
    std_fs::write(repo.join("a/~/n.md"), "# n by the user\n").unwrap();
    let (fetch, user) = fetch_held_while_the_user_commits(&repo, (&fetches, &edits), &editor);
    let fetched = fetch.join().unwrap();
    let made = commit_in(&repo, &dir, "notes", &locks);
    let stays = repo.join(".git/index.lock").exists();
    // The git of the user ends before any check, so that a failed check leaves no process.
    let ended = user.wait_with_output().unwrap().status.success();
    assert!(
        fetched
            .as_ref()
            .is_err_and(|e| e.contains("took more than")),
        "{fetched:?}"
    );
    assert!(
        made.as_ref().is_err_and(|e| e.contains("index.lock")),
        "{made:?}"
    );
    assert!(stays, "the lock of the user stays");
    assert!(ended, "the commit of the user ends");
    assert_eq!(
        git(&repo, &["log", "-1", "--format=%s"], waits::WITHIN).unwrap(),
        "by the user"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-20, NOTESREP-21, NOTESREP-16, FAIL-1 (B4B-201): zendo ended its own commit and recorded its lock, and a live
// process has the lock open. The lock stays while it does; then the next interval removes it.
// The lock goes only where zendo sees the processes of the system in `/proc`: on macOS it stays
// (B4B-210, `with_no_processes_to_see_the_lock_stays_and_the_status_names_it`).
#[cfg(target_os = "linux")]
#[test]
fn a_lock_that_a_live_process_has_open_stays_until_it_ends() {
    let (base, repo, locks) = notes_repo("open-lock");
    let dir = repo.join("a");
    std_fs::write(repo.join("a/~/n.md"), "# n\n").unwrap();
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    let hook = waiting_hook(&base, &repo);
    std_fs::write(repo.join("a/~/n.md"), "# n by hand\n").unwrap();
    assert!(commit_ended_in_its_hook(&repo, &hook).is_err());
    end_hook(&hook);
    git(
        &repo,
        &["config", "--unset", "core.hooksPath"],
        waits::WITHIN,
    )
    .unwrap();
    let lock = repo.join(".git/index.lock");
    // `exec`: the holder is the process that has the lock open, so its kill closes the lock; a shell
    // that forks its last command would leave a child that keeps the lock open (issue #70).
    let mut holder = Command::new("sh")
        .args(["-c", "exec 3<\"$1\"; exec sleep 30", "sh"])
        .arg(&lock)
        .spawn()
        .unwrap();
    let fds = PathBuf::from(format!("/proc/{}/fd", holder.id()));
    waits::wait_until("the holder has the lock open", || {
        std_fs::read_dir(&fds)
            .into_iter()
            .flatten()
            .flatten()
            .any(|fd| std_fs::read_link(fd.path()).is_ok_and(|to| to == lock))
    });
    let (made, stays) = (commit_in(&repo, &dir, "notes", &locks), lock.exists());
    // The holder ends before any check, so that a failed check leaves no process.
    holder.kill().unwrap();
    holder.wait().unwrap();
    assert!(
        made.as_ref().is_err_and(|e| e.contains("index.lock")),
        "{made:?}"
    );
    assert!(stays, "a process has the lock open");
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    assert!(!lock.exists());
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-21, NOTESREP-16, NOTESREP-18 (B4B-201): only a git of zendo that writes the index, and that starts
// with no lock of the index, may leave a lock that zendo removes. The command is the first word
// that is no option and no value of `-c`, as the stage gives it.
#[test]
fn only_a_git_that_writes_the_index_may_leave_a_lock() {
    let (base, repo, _locks) = notes_repo("writers");
    let stage = [
        "-c",
        "core.excludesFile=/dev/null",
        "--work-tree=/x",
        "read-tree",
        "-m",
        "-u",
        "a",
        "b",
    ];
    assert_eq!(super::command(&stage), "read-tree");
    let may = |args: &[&str]| super::super::killed::may_leave_lock(&repo, &super::command(args));
    for writer in [
        &["add", "-A"][..],
        &["commit", "-q"],
        &["merge", "x"],
        &["update-index", "-q", "--refresh"],
        &["checkout-index", "-a"],
        &stage,
    ] {
        assert!(may(writer), "{writer:?}");
    }
    for reader in [
        &["fetch", "-q", "origin"][..],
        &["push", "origin"],
        &["status", "--porcelain"],
        &["-c", "commit", "fetch"],
    ] {
        assert!(!may(reader), "{reader:?}");
    }
    std_fs::write(repo.join(".git/index.lock"), "").unwrap();
    assert!(
        !may(&["commit", "-q"]),
        "a lock that was there before the git is not zendo's"
    );
    let _ = std_fs::remove_dir_all(&base);
}

/// The notes repo with a note, and `.git/index.lock` that zendo's own commit left when zendo ended
/// it at the time limit while its hook ran, as recorded in `.git/zendo/killed-lock`.
fn a_lock_that_zendo_left(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let (base, repo, locks) = notes_repo(name);
    std_fs::write(repo.join("a/~/n.md"), "# n\n").unwrap();
    assert_eq!(commit_in(&repo, &repo.join("a"), "notes", &locks), Ok(true));
    let hook = waiting_hook(&base, &repo);
    std_fs::write(repo.join("a/~/n.md"), "# n by hand\n").unwrap();
    assert!(commit_ended_in_its_hook(&repo, &hook).is_err());
    end_hook(&hook);
    git(
        &repo,
        &["config", "--unset", "core.hooksPath"],
        waits::WITHIN,
    )
    .unwrap();
    assert!(repo.join(".git/index.lock").exists() && repo.join(".git/zendo/killed-lock").exists());
    (base, repo, locks)
}

// NOTESREP-21, NOTESREP-16, NOTESREP-18, FAIL-1, FAIL-6 (B4B-210): where the system shows no processes (no
// `/proc`, as on macOS), zendo cannot be sure that no git uses the lock that its own git left: the
// lock stays, and the failure names it with the step to delete it by hand when no git runs.
#[test]
fn with_no_processes_to_see_the_lock_stays_and_the_status_names_it() {
    let (base, repo, _locks) = a_lock_that_zendo_left("no-proc");
    assert_eq!(
        super::super::killed::clear_killed_in(&repo, &base.join("no-proc")),
        Ok(())
    );
    assert!(repo.join(".git/index.lock").exists(), "the lock stays");
    assert!(
        repo.join(".git/zendo/killed-lock").exists(),
        "the record stays for the next interval"
    );
    let failed = run(&repo, &["add", "-A"], waits::WITHIN).unwrap_err();
    let lock = repo.join(".git/index.lock");
    assert!(
        failed.contains("index.lock")
            && failed.contains("when no git runs")
            && failed.contains(&format!("delete {} by hand", lock.display())),
        "{failed}"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-20, NOTESREP-21, NOTESREP-16, NOTESREP-18, FAIL-1 (B4B-211): zendo recorded a lock as the lock of its own git,
// and a git of the user runs in the repo with no open file of the lock (as a commit that waits
// for its editor after its own write of the index). The lock stays while that git runs; then the
// next interval removes it.
// The lock goes only where zendo sees the processes of the system in `/proc`: on macOS it stays
// (B4B-210, `with_no_processes_to_see_the_lock_stays_and_the_status_names_it`).
#[cfg(target_os = "linux")]
#[test]
fn a_lock_stays_while_a_git_of_the_user_runs_in_the_repo() {
    let (base, repo, locks) = a_lock_that_zendo_left("live-git");
    let bin = base.join("bin");
    std_fs::create_dir_all(&bin).unwrap();
    // A program named `git`, as the system shows its name, that holds no file of the repo open.
    unix_fs::symlink("/bin/sh", bin.join("git")).unwrap();
    // It waits on its input with no child, so that its end ends it whole.
    let mut user = Command::new(bin.join("git"))
        .args(["-c", "read x"])
        .current_dir(&repo)
        .stdin(process::Stdio::piped())
        .spawn()
        .unwrap();
    let comm = format!("/proc/{}/comm", user.id());
    waits::wait_until("the program of the user runs as git", || {
        std_fs::read_to_string(&comm).is_ok_and(|c| c.trim() == "git")
    });
    let dir = repo.join("a");
    let (made, stays) = (
        commit_in(&repo, &dir, "notes", &locks),
        repo.join(".git/index.lock").exists(),
    );
    // The git of the user ends before any check, so that a failed check leaves no process.
    user.kill().unwrap();
    user.wait().unwrap();
    assert!(
        made.as_ref().is_err_and(|e| e.contains("index.lock")),
        "{made:?}"
    );
    assert!(stays, "a git of the user runs in the repo");
    assert_eq!(commit_in(&repo, &dir, "notes", &locks), Ok(true));
    assert!(!repo.join(".git/index.lock").exists());
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-16, FAIL-6 (B4B-230): the step names only the lock of the index of the repo, the lock
// that the failure names. A failure on the lock of an index of zendo's own in `.git/zendo` gets no
// step about `.git/index.lock`, and neither does another failure of git while that lock is there.
#[test]
fn the_step_is_only_for_the_lock_of_the_index_that_fails() {
    let (base, repo, locks) = notes_repo("step-of-lock");
    std_fs::write(repo.join("a/~/n.md"), "# n\n").unwrap();
    assert_eq!(commit_in(&repo, &repo.join("a"), "notes", &locks), Ok(true));
    std_fs::create_dir_all(repo.join(".git/zendo")).unwrap();
    let (index, merge) = (
        repo.join(".git/index.lock"),
        repo.join(".git/zendo/merge-index"),
    );
    std_fs::write(&index, "").unwrap();
    std_fs::write(merge.with_file_name("merge-index.lock"), "").unwrap();
    let env = [("GIT_INDEX_FILE", merge.as_os_str())];
    let own = with_env(&repo, &["read-tree", "HEAD"], None, &env, waits::WITHIN).unwrap_err();
    assert!(
        own.contains("merge-index.lock") && !own.contains("by hand"),
        "{own}"
    );
    let other = run(
        &repo,
        &["rev-parse", "--verify", "-q", "no-such-commit^{commit}"],
        waits::WITHIN,
    )
    .unwrap_err();
    assert!(!other.contains("by hand"), "{other}");
    std_fs::remove_file(merge.with_file_name("merge-index.lock")).unwrap();
    let failed = run(&repo, &["add", "-A"], waits::WITHIN).unwrap_err();
    assert!(
        failed.contains("by hand")
            && failed.contains(&std_fs::canonicalize(&index).unwrap().display().to_string()),
        "{failed}"
    );
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-16, FAIL-6 (B4B-240): git speaks the language of the user. The step for the lock of the
// index comes in each language: zendo finds the lock by its path, not by the words of git.
#[test]
fn the_step_comes_in_each_language_of_git() {
    let (base, repo, locks) = notes_repo("step-language");
    std_fs::write(repo.join("a/~/n.md"), "# n\n").unwrap();
    assert_eq!(commit_in(&repo, &repo.join("a"), "notes", &locks), Ok(true));
    let lock = repo.join(".git/index.lock");
    std_fs::write(&lock, "").unwrap();
    let real = std_fs::canonicalize(&lock).unwrap();
    let env = [
        ("LC_ALL", OsStr::new("de_AT.UTF-8")),
        ("LANGUAGE", OsStr::new("de")),
    ];
    let german = with_env(&repo, &["add", "-A"], None, &env, waits::WITHIN).unwrap_err();
    let translated = [
        format!(
            "Schwerwiegend: Konnte '{}' nicht erstellen: Datei existiert.",
            real.display()
        ),
        format!(
            "фатальная ошибка: не удалось создать «{}»: Файл существует.",
            lock.display()
        ),
    ];
    for failed in iter::once(german).chain(
        translated
            .into_iter()
            .map(|t| super::super::killed::with_step(&repo, t)),
    ) {
        assert!(
            failed.contains("by hand")
                && failed.contains(&format!("delete {} by hand", real.display())),
            "{failed}"
        );
    }
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-16, FAIL-6 (B4B-241): git failed on the lock of the index, and the lock went before
// zendo tells the failure: no step tells the user to delete a file that is not there.
#[test]
fn a_lock_that_is_gone_gets_no_step() {
    let (base, repo, _locks) = notes_repo("step-gone");
    let lock = repo.join(".git/index.lock");
    let failed = super::super::killed::with_step(
        &repo,
        format!("fatal: Unable to create '{}': File exists.", lock.display()),
    );
    assert!(!failed.contains("by hand"), "{failed}");
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-16, FAIL-6 (B4B-250): the notes repo is a linked worktree, or keeps its git folder
// apart: `.git` is a file that names the git folder, and the lock of the index is there. The step
// names that lock.
#[test]
fn the_step_finds_the_lock_where_the_git_file_points() {
    let (base, repo, locks) = notes_repo("git-file");
    std_fs::write(repo.join("a/~/n.md"), "# n\n").unwrap();
    assert_eq!(commit_in(&repo, &repo.join("a"), "notes", &locks), Ok(true));
    let wt = base.join("wt");
    git(
        &repo,
        &["worktree", "add", "-q", "-b", "wt", &wt.to_string_lossy()],
        waits::WITHIN,
    )
    .unwrap();
    let sep = base.join("sep");
    git(
        &base,
        &[
            "init",
            "-q",
            "--separate-git-dir",
            &base.join("sep.git").to_string_lossy(),
            &sep.to_string_lossy(),
        ],
        waits::WITHIN,
    )
    .unwrap();
    // A `.git` file can name the git folder by a path from its own folder, as a submodule does
    // (B4B-270).
    let rel = base.join("rel");
    std_fs::create_dir_all(&rel).unwrap();
    std_fs::write(rel.join(".git"), "gitdir: ../sep.git\n").unwrap();
    for (work, lock) in [
        (&wt, repo.join(".git/worktrees/wt/index.lock")),
        (&sep, base.join("sep.git/index.lock")),
        (&rel, base.join("sep.git/index.lock")),
    ] {
        std_fs::write(&lock, "").unwrap();
        let failed = run(work, &["add", "-A"], waits::WITHIN).unwrap_err();
        assert!(
            failed.contains(&format!(
                "delete {} by hand",
                std_fs::canonicalize(&lock).unwrap().display()
            )),
            "{work:?}: {failed}"
        );
    }
    let _ = std_fs::remove_dir_all(&base);
}

// NOTESREP-16 (B4B-251): the notes repo is reached through a link. Git names the lock by its
// resolved path, and another message can name it by the path as given: each gets the step.
#[test]
fn the_step_finds_the_lock_by_each_form_of_its_path() {
    let (base, repo, _locks) = notes_repo("link-path");
    let link = base.join("link");
    unix_fs::symlink(&repo, &link).unwrap();
    std_fs::write(repo.join(".git/index.lock"), "").unwrap();
    let resolved = run(&link, &["add", "-A"], waits::WITHIN).unwrap_err();
    let given = super::super::killed::with_step(
        &link,
        format!(
            "fatal: Unable to create '{}': File exists.",
            link.join(".git/index.lock").display()
        ),
    );
    for failed in [resolved, given] {
        assert!(failed.contains("by hand"), "{failed}");
    }
    let _ = std_fs::remove_dir_all(&base);
}
