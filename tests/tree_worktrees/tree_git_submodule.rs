//! The submodules of a checkout in its changes and in its diff (FILES-111, FILES-116), in
//! repositories that the program `git` makes (ADR 0049, Tests: a test that starts a program is in
//! the root `tests/`).
use std::path::{Path, PathBuf};
use std::{env, fs, process};
use zendo::core::shared::tree::ChangeKind;
use zendo::core::shared::tree::worktree::Change;
use zendo::runtime::docs::tree_git::{changes, diff};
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

// FILES-116: the diff of the recap holds the change of a tracked file of a submodule against its
// recorded commit, and no text of a file that git does not track in the submodule.
#[test]
fn the_recap_diff_shows_the_files_of_a_submodule() {
    let d = repo("recap");
    fs::write(d.join("lib/loose.txt"), "the text of a loose file\n").unwrap();
    let diffed = diff(&d, 100_000, Some("main"));
    assert!(
        diffed.contains("lib/a.txt") && diffed.contains("+two"),
        "{diffed}"
    );
    assert!(!diffed.contains("the text of a loose file"), "{diffed}");
    let _ = fs::remove_dir_all(d.parent().unwrap());
}

// FILES-111: a submodule whose recorded commit changed, but whose files are those of its base,
// shows no row.
#[test]
fn a_submodule_with_no_changed_file_shows_no_row() {
    let d = repo("same-files");
    let lib = d.join("lib");
    git(&lib, &["commit", "-q", "-am", "two"]);
    fs::write(lib.join("a.txt"), "one\n").unwrap();
    git(&lib, &["commit", "-q", "-am", "back"]);
    git(&d, &["commit", "-q", "-am", "record lib"]);
    assert!(kinds(&changes(&d, Some("main")).unwrap()).is_empty());
    let _ = fs::remove_dir_all(d.parent().unwrap());
}
