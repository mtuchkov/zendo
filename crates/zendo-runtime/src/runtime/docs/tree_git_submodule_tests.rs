//! The submodules of a checkout in its changes (FILES-112, FILES-115), with the items of the
//! runtime that only its unit tests reach: `changes_at` and `holder`. The tests of the changes and
//! of the diff through the public functions are in the root `tests/tree_worktrees/
//! tree_git_submodule.rs` (ADR 0049).
use super::super::tree_git::changes;
use super::{Change, GITLINK, Path, PathBuf, changes_at, holder};
use crate::core::shared::tree::ChangeKind;
use std::{env, fs, process};
use zendo_test_support::test_folder;

fn git(dir: &Path, args: &[&str]) {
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
}

/// The checkout `repo` on the branch `agent` from `main`, which records the submodule `lib`; on
/// `agent`, `lib/a.txt` has a change that is not committed. The folder of the test is its own, and
/// a run that stopped before leaves nothing behind.
fn repo(name: &str) -> PathBuf {
    let top = test_folder::own(
        env::temp_dir().join(format!("zendo-tree-sub-{name}-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&top);
    let (lib, d) = (top.join("lib"), top.join("repo"));
    for (dir, file) in [(&lib, "a.txt"), (&d, "x.md")] {
        fs::create_dir_all(dir).unwrap();
        git(dir, &["init", "-q", "-b", "main"]);
        fs::write(dir.join(file), "one\n").unwrap();
        git(dir, &["add", "."]);
        git(dir, &["commit", "-q", "-m", "start"]);
    }
    git(
        &d,
        &["submodule", "add", "-q", lib.to_str().unwrap(), "lib"],
    );
    git(&d, &["commit", "-q", "-m", "lib"]);
    git(&d, &["switch", "-q", "-c", "agent"]);
    fs::write(d.join("lib/a.txt"), "one\ntwo\n").unwrap();
    d
}

fn kinds(found: &[Change]) -> Vec<(String, ChangeKind)> {
    found
        .iter()
        .map(|c| (c.rel.display().to_string(), c.kind.clone()))
        .collect()
}

// FILES-115: a submodule that is not checked out, one whose repository lacks the recorded commit,
// and one that the checkout deleted, stay one row.
#[test]
fn a_submodule_that_is_not_there_stays_one_row() {
    let d = repo("one-row");
    assert_eq!(
        kinds(&changes(&d, Some("main")).unwrap()),
        [("lib/a.txt".into(), ChangeKind::Modified)]
    );
    // The base records a commit that the repository of the submodule does not have.
    let lost = "1".repeat(40);
    git(
        &d,
        &[
            "update-index",
            "--cacheinfo",
            &format!("{GITLINK},{lost},lib"),
        ],
    );
    git(&d, &["commit", "-q", "-m", "lost"]);
    git(&d, &["branch", "-f", "lost"]);
    git(&d, &["reset", "-q", "--soft", "HEAD~1"]);
    git(&d, &["add", "lib"]);
    assert_eq!(
        kinds(&changes_at(&d, Some("lost")).unwrap()),
        [("lib".into(), ChangeKind::Modified)],
        "no recorded commit"
    );
    git(
        &d,
        &[
            "-c",
            "submodule.recurse=false",
            "submodule",
            "deinit",
            "-q",
            "-f",
            "lib",
        ],
    );
    fs::write(d.join("x.md"), "two\n").unwrap();
    git(
        &d,
        &[
            "update-index",
            "--cacheinfo",
            &format!("{GITLINK},{},lib", "2".repeat(40)),
        ],
    );
    assert_eq!(
        kinds(&changes(&d, Some("main")).unwrap()),
        [
            ("lib".into(), ChangeKind::Modified),
            ("x.md".into(), ChangeKind::Modified)
        ],
        "not checked out"
    );
    git(&d, &["rm", "-q", "--cached", "lib"]);
    assert_eq!(
        kinds(&changes(&d, Some("main")).unwrap())[0],
        ("lib".into(), ChangeKind::Deleted),
        "deleted"
    );
    let _ = fs::remove_dir_all(d.parent().unwrap());
}

// FILES-112: the holder of a file is the outermost folder with a repository of its own.
#[test]
fn the_holder_of_a_file_is_the_outermost_submodule() {
    let d = repo("holder");
    assert_eq!(
        holder(&d, "lib/a.txt"),
        Some(("lib".into(), "a.txt".into()))
    );
    assert_eq!(holder(&d, "x.md"), None);
    // The checkout itself, in any spelling, is no submodule of it (WORK-17).
    assert_eq!(holder(&d, "./x.md"), None);
    assert_eq!(
        holder(&d, "lib/../x.md"),
        None,
        "a path that leaves the submodule"
    );
    assert_eq!(
        holder(&d, "./lib/a.txt"),
        Some(("./lib".into(), "a.txt".into()))
    );
    let _ = fs::remove_dir_all(d.parent().unwrap());
}
