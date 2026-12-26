//! Git for the base of the worktree changed view and of the delta in another language of git
//! (WORK-17): the tests that read with `file_in` and the environment of git, which only the unit
//! tests reach; no public read takes the language of git. The other tests are in the root
//! `tests/tree_worktrees/tree_git_base.rs` (ADR 0049).
use super::super::tree_git_read::{file_in, read_at};
use super::Path;
use crate::core::shared::base_git;
use crate::core::shared::tree::base::Rev;
use std::ffi::OsStr;
use std::path::PathBuf;
use std::{env, fs as std_fs, process};
use zendo_test_support::test_folder;

fn git(dir: &Path, args: &[&str]) {
    out(dir, args);
}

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
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A folder of the test of its own; a run that stopped before leaves nothing behind.
fn folder(name: &str) -> PathBuf {
    let d = test_folder::own(
        env::temp_dir().join(format!("zendo-tree-base-{name}-{}", test_folder::tag())),
    );
    let _ = std_fs::remove_dir_all(&d);
    std_fs::create_dir_all(&d).unwrap();
    d
}

/// A repository on `main` with `a.md`, and the branch `topic` with one more commit that changes it.
fn repo(name: &str) -> PathBuf {
    let d = folder(name);
    git(&d, &["init", "-q", "-b", "main"]);
    std_fs::write(d.join("a.md"), "# a\n").unwrap();
    git(&d, &["add", "."]);
    git(&d, &["commit", "-q", "-m", "one"]);
    git(&d, &["branch", "topic"]);
    git(&d, &["checkout", "-q", "topic"]);
    std_fs::write(d.join("a.md"), "# a\n\ntopic\n").unwrap();
    git(&d, &["commit", "-q", "-am", "topic"]);
    d
}

/// The language of git for one command: German, whose messages differ from English.
fn german() -> [(&'static str, &'static OsStr); 3] {
    [
        ("LC_ALL", OsStr::new("de_DE.UTF-8")),
        ("LANG", OsStr::new("de_DE.UTF-8")),
        ("LANGUAGE", OsStr::new("de")),
    ]
}

// WORK-17: after the check of the commit, only a path that the commit does not have is a new file;
// a broken object of git is not read, with the error of git, in any language of git.
#[test]
fn a_broken_object_is_not_read() {
    let d = repo("broken");
    let blob = out(&d, &["rev-parse", "main:a.md"]).trim().to_string();
    let object = d.join(".git/objects").join(&blob[..2]).join(&blob[2..]);
    let _ = std_fs::remove_file(&object);
    std_fs::write(&object, "not an object").unwrap();
    let read = read_at(&d, "a.md", &Rev::Branch("main".into()));
    assert_eq!(read.text, None);
    assert!(
        read.said.unread.is_some(),
        "a broken object is no new file: {read:?}"
    );
    assert!(
        file_in(&d, "refs/heads/main", "a.md", &german()).is_err(),
        "in German too"
    );
    let new = read_at(&d, "nowhere.md", &Rev::Branch("main".into()));
    assert_eq!(
        (new.text, new.said.unread),
        (None, None),
        "a path that main does not have is a new file"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// WORK-17: a file that the commit does not have is a new file also when git speaks another
// language; a file that it has gives its text.
#[test]
fn a_new_file_is_new_in_any_language_of_git() {
    let d = repo("language");
    assert_eq!(
        file_in(&d, "refs/heads/main", "nowhere.md", &german()),
        Ok(None)
    );
    assert_eq!(
        file_in(&d, "refs/heads/main", "a.md", &german()),
        Ok(Some("# a\n".into()))
    );
    assert!(
        file_in(&d, "refs/heads/elsewhere", "a.md", &german()).is_err(),
        "no such commit"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// ADR 0043, COMP-6: a command of the base window answers with the answer of the window only.
const _: fn(base_git::Cmd) -> base_git::Answer = super::perform;
