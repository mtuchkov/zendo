//! The default base `main` of a worktree, and the local branch `main` that zendo makes from
//! `origin/main` when the repository has no local `main` (FILES-97, FILES-128, FILES-147,
//! FILES-148), in real git repositories (ADR 0049, Tests: a test that starts a program is in the
//! root `tests/`).
use std::path::{Path, PathBuf};
use std::process;
use std::sync::{Arc, Barrier};
use std::{env, fs, thread};
use zendo::core::shared::tree::base::Rev;
use zendo::core::shared::tree::{Scan, Scanned, Want};
use zendo::runtime::docs::tree_git::{self, DefaultBase};
use zendo::runtime::docs::tree_git_base::make_main;
use zendo::runtime::docs::tree_git_read::read_at;
use zendo_test_support::test_folder;

/// The words of FILES-128, whole.
const NEITHER: &str = "no main and no origin/main: create main or choose a base in the tree head";

/// Run git in `dir`, as a test user: its output.
fn out(dir: &Path, args: &[&str]) -> String {
    let out = process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Whether the repository of `dir` has the local branch `main`.
fn has_main(dir: &Path) -> bool {
    process::Command::new("git")
        .args(["rev-parse", "--verify", "-q", "refs/heads/main"])
        .current_dir(dir)
        .output()
        .unwrap()
        .status
        .success()
}

/// The folder of the test, its own, with the bare repository `origin.git` whose `main` has `a.md`;
/// a run that stopped before leaves nothing behind.
fn with_origin(name: &str) -> PathBuf {
    let top = test_folder::own(
        env::temp_dir().join(format!("zendo-tree-main-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&top);
    let src = top.join("src");
    fs::create_dir_all(&src).unwrap();
    out(&src, &["init", "-q", "-b", "main"]);
    fs::write(src.join("a.md"), "# a\n").unwrap();
    out(&src, &["add", "."]);
    out(&src, &["commit", "-q", "-m", "one"]);
    out(&top, &["clone", "-q", "--bare", "src", "origin.git"]);
    top
}

/// A clone `repo` of a repository with `a.md` on `main`, beside its bare `origin.git`, with the
/// worktree `.worktrees/1` on the branch `agent`, whose commit changes `a.md`. The clone has
/// `origin/main` and no local `main`: its main checkout is on no branch. The folder of the test is
/// its own, and a run that stopped before leaves nothing behind.
fn clone_without_main(name: &str) -> PathBuf {
    let top = with_origin(name);
    out(&top, &["clone", "-q", "origin.git", "repo"]);
    let d = top.join("repo");
    out(
        &d,
        &["worktree", "add", "-q", ".worktrees/1", "-b", "agent"],
    );
    let wt = d.join(".worktrees/1");
    fs::write(wt.join("a.md"), "# a\n\nby the agent\n").unwrap();
    out(&wt, &["commit", "-q", "-am", "agent"]);
    out(&d, &["checkout", "-q", "--detach"]);
    out(&d, &["branch", "-D", "-q", "main"]);
    d
}

/// The scan of the worktree changed view of `.worktrees/1` of `root`, with no chosen base.
fn changed(root: &Path) -> Scanned {
    tree_git::answer(Scan {
        root: root.to_path_buf(),
        want: Want::Changes {
            worktree: ".worktrees/1".into(),
            base: None,
        },
        notes: None,
        named: Vec::new(),
    })
}

fn names(found: &Scanned) -> Vec<String> {
    let changes = found.changes.clone().expect("changes").expect("no error");
    changes
        .into_iter()
        .map(|c| c.rel.display().to_string())
        .collect()
}

fn remove(d: &Path) {
    let _ = fs::remove_dir_all(d.parent().unwrap());
}

// FILES-97: a worktree counts only from the local `main`, never from `origin/main`; without a
// local `main`, the scan and the delta tell that `main` can come from `origin/main` (FILES-147).
#[test]
fn a_worktree_without_main_tells_that_main_can_come_from_origin_main() {
    let d = clone_without_main("tells");
    let wt = d.join(".worktrees/1");
    let found = changed(&d);
    assert!(found.main_from_origin, "{found:?}");
    assert_eq!(found.against.as_deref(), Some("main"));
    assert!(matches!(found.changes, Some(Err(_))), "{found:?}");
    let read = read_at(&wt, "a.md", &Rev::MergeBase(None));
    assert_eq!(read.said.main_from_origin.as_deref(), Some(wt.as_path()));
    assert_eq!(read.said.base.as_deref(), Some("main"));
    assert!(read.said.missing.is_some(), "{read:?}");
    assert!(tree_git::changes(&wt, None).is_err(), "no origin/main");
    assert!(!has_main(&d), "a scan and a read make no branch");
    remove(&d);
}

// FILES-147: `main` comes at the commit of `origin/main`, with `origin/main` as its upstream; no
// checkout: `HEAD`, the index and the files stay. Then the worktree counts from `main`.
#[test]
fn main_is_made_from_origin_main_with_its_upstream() {
    let d = clone_without_main("made");
    let wt = d.join(".worktrees/1");
    fs::write(wt.join("new.md"), "new\n").unwrap();
    let before = |dir: &Path| {
        (
            out(dir, &["rev-parse", "HEAD"]),
            out(dir, &["status", "-s"]),
        )
    };
    let (root_was, wt_was) = (before(&d), before(&wt));
    assert_eq!(make_main(&d), Ok(true));
    assert_eq!(
        out(&d, &["rev-parse", "refs/heads/main"]),
        out(&d, &["rev-parse", "refs/remotes/origin/main"])
    );
    assert_eq!(out(&d, &["config", "branch.main.remote"]), "origin");
    assert_eq!(out(&d, &["config", "branch.main.merge"]), "refs/heads/main");
    assert_eq!((before(&d), before(&wt)), (root_was, wt_was), "no checkout");
    let found = changed(&d);
    assert!(!found.main_from_origin);
    assert_eq!(names(&found), ["a.md", "new.md"]);
    let read = read_at(&wt, "a.md", &Rev::MergeBase(None));
    assert_eq!(
        (read.text.as_deref(), read.said.base.as_deref()),
        (Some("# a\n"), Some("main"))
    );
    remove(&d);
}

// FILES-148: two runs at once make one `main`: the other run takes the `main` that is there. A
// `main` that is there is never moved.
#[test]
fn two_runs_make_one_main_and_an_existing_main_stays() {
    let d = clone_without_main("race");
    let start = Arc::new(Barrier::new(2));
    let runs: Vec<_> = (0..2)
        .map(|_| {
            let (d, start) = (d.clone(), Arc::clone(&start));
            thread::spawn(move || {
                start.wait();
                make_main(&d)
            })
        })
        .collect();
    let mut made: Vec<Result<bool, String>> = runs.into_iter().map(|r| r.join().unwrap()).collect();
    made.sort();
    assert_eq!(made, [Ok(false), Ok(true)]);
    out(&d, &["branch", "-f", "main", "agent"]);
    let at = out(&d, &["rev-parse", "refs/heads/main"]);
    assert_eq!(make_main(&d), Ok(false));
    assert_eq!(out(&d, &["rev-parse", "refs/heads/main"]), at, "not moved");
    remove(&d);
}

// FILES-148: when git refuses, as for an `origin/main` of no remote, no branch comes and the error
// of git says why.
#[test]
fn a_refusal_of_git_makes_no_main() {
    let d = clone_without_main("refused");
    out(&d, &["remote", "rename", "origin", "far"]);
    out(
        &d,
        &[
            "update-ref",
            "refs/remotes/origin/main",
            "refs/remotes/far/main",
        ],
    );
    assert!(changed(&d).main_from_origin);
    let e = make_main(&d).unwrap_err();
    assert!(e.contains("tracking"), "{e}");
    assert!(!has_main(&d));
    remove(&d);
}

// FILES-148, FILES-147: a checkout on the unborn branch `main`, as a new repository that fetched
// `origin` has, would get a `HEAD` with an empty index from a new `main`, so that `git status` shows
// each file deleted: zendo makes no `main`, says why, and the checkout stays as it was.
#[test]
fn a_checkout_on_an_unborn_main_gets_no_main() {
    let top = with_origin("unborn");
    let d = top.join("repo");
    fs::create_dir_all(&d).unwrap();
    out(&d, &["init", "-q", "-b", "main"]);
    out(&d, &["remote", "add", "origin", "../origin.git"]);
    out(&d, &["fetch", "-q", "origin"]);
    out(
        &d,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "agent",
            ".worktrees/1",
            "origin/main",
        ],
    );
    let status = out(&d, &["status", "-s"]);
    assert!(changed(&d).main_from_origin);
    let e = make_main(&d).unwrap_err();
    assert!(e.contains("unborn branch main"), "{e}");
    assert!(!has_main(&d));
    assert_eq!(out(&d, &["status", "-s"]), status, "the checkout stays");
    remove(&d);
}

// FILES-128: with neither `main` nor `origin/main`, the view and the delta say so and how to go
// on, whole, in a worktree and in the main checkout; no other branch, such as `master`, is the
// base, and nothing can come from `origin/main`.
#[test]
fn neither_main_nor_origin_main_says_what_to_do() {
    let d = clone_without_main("neither");
    let wt = d.join(".worktrees/1");
    out(&d, &["branch", "master", "agent"]);
    out(&d, &["update-ref", "-d", "refs/remotes/origin/main"]);
    let found = changed(&d);
    assert!(!found.main_from_origin);
    assert_eq!(found.changes, Some(Err(NEITHER.to_string())));
    for dir in [&wt, &d] {
        assert_eq!(tree_git::changes(dir, None), Err(NEITHER.to_string()));
    }
    let read = read_at(&wt, "a.md", &Rev::MergeBase(None));
    assert_eq!(read.said.missing.as_deref(), Some(NEITHER));
    assert_eq!(read.said.main_from_origin, None);
    remove(&d);
}

// FILES-97, FILES-81: git gets the full ref of the default base, so a local branch named
// `origin/main` or a tag named `main` does not stand for it; the view and the delta name it short.
#[test]
fn the_default_base_counts_from_its_full_ref() {
    let d = clone_without_main("full-ref");
    let wt = d.join(".worktrees/1");
    out(&d, &["branch", "origin/main", "agent"]);
    out(&d, &["checkout", "-q", "--detach", "agent"]);
    let read = read_at(&d, "a.md", &Rev::MergeBase(None));
    assert_eq!(
        (read.text.as_deref(), read.said.base.as_deref()),
        (Some("# a\n"), Some("origin/main")),
        "the main checkout counts from refs/remotes/origin/main"
    );
    assert_eq!(
        tree_git::changes(&d, None).map(|c| c.iter().any(|c| c.rel.ends_with("a.md"))),
        Ok(true)
    );
    assert_eq!(make_main(&d), Ok(true));
    out(&d, &["tag", "main", "agent"]);
    let read = read_at(&wt, "a.md", &Rev::MergeBase(None));
    assert_eq!(
        (read.text.as_deref(), read.said.base.as_deref()),
        (Some("# a\n"), Some("main")),
        "the worktree counts from refs/heads/main"
    );
    let found = changed(&d);
    assert_eq!(names(&found), ["a.md"]);
    remove(&d);
}

// FILES-81, FILES-97: a main checkout whose git folder is elsewhere (`--separate-git-dir`, a `.git`
// file) is still the main checkout: it counts from `origin/main` and makes no `main`; a worktree of
// it still needs the local `main`.
#[test]
fn a_main_checkout_with_a_git_file_counts_from_origin_main() {
    let top = with_origin("git-file");
    let d = top.join("repo");
    let sep = top.join("sep.git").display().to_string();
    out(
        &top,
        &[
            "init",
            "-q",
            "-b",
            "main",
            "--separate-git-dir",
            &sep,
            "repo",
        ],
    );
    assert!(d.join(".git").is_file());
    fs::write(d.join("a.md"), "# a\n").unwrap();
    out(&d, &["add", "."]);
    out(&d, &["commit", "-q", "-m", "one"]);
    out(&d, &["update-ref", "refs/remotes/origin/main", "main"]);
    out(
        &d,
        &["worktree", "add", "-q", ".worktrees/1", "-b", "agent"],
    );
    out(&d, &["checkout", "-q", "--detach"]);
    out(&d, &["branch", "-D", "-q", "main"]);
    assert_eq!(
        tree_git::default_base(&d),
        Ok(DefaultBase::Is("refs/remotes/origin/main"))
    );
    assert_eq!(
        tree_git::default_base(&d.join(".worktrees/1")),
        Ok(DefaultBase::MainFromOrigin)
    );
    remove(&d);
}
