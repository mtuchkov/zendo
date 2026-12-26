//! The commit of the sync beside the writes of zendo, each test with its notes repo and its lock
//! files in a folder of its own: the tests that reach `run`, `stage` or `with_env`, which only the
//! unit tests reach, and start git only through the code of the sync. The tests that start a
//! program of their own are in the root `tests/cli_ops/notes_sync_writes.rs` (ADR 0049).
use super::{Duration, OsStr, Path, git, run, with_env};
use crate::atomic;
use crate::setup::sync::stage::commit_in;
use std::os::unix::fs as unix_fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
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
