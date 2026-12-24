//! The files of a submodule in the worktree changed view and in the delta, against the commit of
//! the submodule that the base records (FILES-111 to FILES-114), in real git repositories.

use std::path::{Path, PathBuf};
use std::{env, fs, process};
use zendo::core::shared::tree::base::Rev;
use zendo::core::shared::tree::{ChangeKind, worktree};
use zendo::runtime::docs::tree_git_read::{read_at, read_head};
use zendo::runtime::platform::tree_git::changes;
use zendo_test_support::test_folder;

/// Run git in `dir`, as a test user; file URLs of submodules are allowed.
fn git(dir: &Path, args: &[&str]) -> String {
    let out = process::Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "protocol.file.allow=always",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn write(p: PathBuf, text: &str) {
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap();
}

/// A repository `name` in `top` with one commit of `files`.
fn origin(top: &Path, name: &str, files: &[(&str, &str)]) -> PathBuf {
    let d = top.join(name);
    fs::create_dir_all(&d).unwrap();
    git(&d, &["init", "-q", "-b", "main"]);
    files
        .iter()
        .for_each(|(rel, text)| write(d.join(rel), text));
    git(&d, &["add", "."]);
    git(&d, &["commit", "-q", "-m", "start"]);
    d
}

/// The checkout `repo` on the branch `agent` from `main`. `main` records the submodule `lib`, which
/// has the submodule `inner`. On `agent`: a commit of `lib` that changes `a.txt`, recorded, and one
/// more that changes `a.txt` again, not recorded; a change of `b.txt` that is not committed; a move
/// of `c.txt`; the new file `n.txt` that git does not track; a change of `inner/i.txt`; and the new
/// submodule `fresh`, recorded. The folder of the test is its own, and a run that stopped before
/// leaves nothing behind.
fn repo(name: &str) -> PathBuf {
    let top = test_folder::own(
        env::temp_dir().join(format!("zendo-wt-sub-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&top);
    fs::create_dir_all(&top).unwrap();
    let inner = origin(&top, "inner", &[("i.txt", "i\n")]);
    let lib = origin(
        &top,
        "lib",
        &[
            ("a.txt", "a\n"),
            ("b.txt", "b\n"),
            (
                "c.txt",
                "c, a text that git takes for the same file after a move\n",
            ),
        ],
    );
    git(
        &lib,
        &["submodule", "add", "-q", inner.to_str().unwrap(), "inner"],
    );
    git(&lib, &["commit", "-q", "-m", "inner"]);
    let fresh = origin(&top, "fresh", &[("f.txt", "f\n")]);
    let d = origin(&top, "repo", &[("x.md", "# x\n")]);
    git(
        &d,
        &["submodule", "add", "-q", lib.to_str().unwrap(), "lib"],
    );
    git(&d, &["submodule", "update", "-q", "--init", "--recursive"]);
    git(&d, &["commit", "-q", "-m", "lib"]);
    git(&d, &["switch", "-q", "-c", "agent"]);
    let sub = d.join("lib");
    write(sub.join("a.txt"), "a\nrecorded\n");
    git(&sub, &["commit", "-q", "-am", "a"]);
    git(&d, &["commit", "-q", "-am", "record lib"]);
    write(sub.join("a.txt"), "a\nrecorded\nlater\n");
    git(&sub, &["commit", "-q", "-am", "a again"]);
    write(sub.join("b.txt"), "b\nnot committed\n");
    git(&sub, &["mv", "c.txt", "c2.txt"]);
    write(sub.join("n.txt"), "n\n");
    write(sub.join("inner/i.txt"), "i\nchanged\n");
    git(
        &d,
        &["submodule", "add", "-q", fresh.to_str().unwrap(), "fresh"],
    );
    git(&d, &["commit", "-q", "-m", "fresh"]);
    d
}

fn kinds(found: &[worktree::Change]) -> Vec<(String, ChangeKind)> {
    found
        .iter()
        .map(|c| (c.rel.display().to_string(), c.kind.clone()))
        .collect()
}

// FILES-111, FILES-113, FILES-114: the files of a changed submodule show with their kinds under its
// folder, against the commit that the merge base records; a submodule in it counts from the commit
// that the outer one records; a new submodule has only new files; no row of a submodule itself.
#[test]
fn a_submodule_lists_its_files_against_the_commit_of_the_base() {
    let d = repo("list");
    let found = changes(&d, Some("main")).unwrap();
    let moved = |to: &str| ChangeKind::MovedTo(to.into());
    assert_eq!(
        kinds(&found),
        [
            (".gitmodules".into(), ChangeKind::Modified),
            ("fresh/f.txt".into(), ChangeKind::Added),
            ("lib/a.txt".into(), ChangeKind::Modified),
            ("lib/b.txt".into(), ChangeKind::Modified),
            ("lib/c.txt".into(), moved("lib/c2.txt")),
            (
                "lib/c2.txt".into(),
                ChangeKind::MovedFrom("lib/c.txt".into())
            ),
            ("lib/inner/i.txt".into(), ChangeKind::Modified),
            ("lib/n.txt".into(), ChangeKind::Added),
        ]
    );
    let _ = fs::remove_dir_all(d.parent().unwrap());
}

// FILES-112: the delta of a file of a submodule reads the file at the commit of the submodule that
// the commit of its base records, not at the last commit of the submodule.
#[test]
fn the_delta_of_a_file_of_a_submodule_reads_the_recorded_commit() {
    let d = repo("delta");
    let at = |rev: Rev, rel: &str| read_at(&d, rel, &rev).text;
    assert_eq!(
        at(Rev::MergeBase(Some("main".into())), "lib/a.txt").as_deref(),
        Some("a\n")
    );
    assert_eq!(
        at(Rev::Branch("main".into()), "lib/a.txt").as_deref(),
        Some("a\n")
    );
    assert_eq!(
        at(Rev::MergeBase(Some("main".into())), "lib/inner/i.txt").as_deref(),
        Some("i\n"),
        "FILES-113: the inner submodule"
    );
    assert_eq!(
        read_head(&d, "lib/a.txt").text.as_deref(),
        Some("a\nrecorded\n"),
        "git HEAD records the first commit of lib"
    );
    assert_eq!(
        at(Rev::MergeBase(Some("main".into())), "fresh/f.txt"),
        None,
        "FILES-114: main has no fresh"
    );
    assert_eq!(
        read_at(&d, "lib/a.txt", &Rev::MergeBase(Some("main".into())))
            .said
            .unread,
        None
    );
    let _ = fs::remove_dir_all(d.parent().unwrap());
}
