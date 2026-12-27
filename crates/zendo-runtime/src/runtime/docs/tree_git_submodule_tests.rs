//! The holder of a file in a checkout with a submodule (FILES-112): `holder`, which only the unit
//! tests reach. The tests of the changes and of the diff of a submodule through the public
//! functions are in the root `tests/tree_worktrees/tree_git_submodule.rs` (ADR 0049).
use super::{Path, PathBuf, holder};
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
