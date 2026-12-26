//! Git for the base of the worktree changed view and of the delta, in real git repositories
//! (FILES-91 to FILES-97, WORK-14): the tests that reach the reads of the runtime that only its unit
//! tests reach (`file_at`, `file_in`). The tests through the public functions are in the root
//! `tests/tree_worktrees/tree_git_base.rs` (ADR 0049).
use super::super::tree_git_read::{file_at, file_in, read_at, read_head};
use super::Path;
use crate::core::shared::base_git;
use crate::core::shared::tree::base::Rev;
use std::ffi::OsStr;
#[cfg(unix)]
use std::os::unix::fs as unix_fs;
use std::path::PathBuf;
use std::process::Stdio;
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

// WORK-17: a path is read as it is, never as a pattern of git: `:a.md` is its own file beside
// `a.md`, and a name that looks like magic of git is a new file, not an error.
#[test]
fn a_path_is_read_as_it_is() {
    let d = repo("literal");
    std_fs::write(d.join(":a.md"), "colon\n").unwrap();
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "colon"]);
    assert_eq!(file_at(&d, "HEAD", ":a.md"), Ok(Some("colon\n".into())));
    assert_eq!(
        file_at(&d, "HEAD", "a.md"),
        Ok(Some("# a\n\ntopic\n".into()))
    );
    for name in [":(glob)y", ":!x", ":/a.md"] {
        assert_eq!(file_at(&d, "HEAD", name), Ok(None), "{name}");
    }
    let _ = std_fs::remove_dir_all(&d);
}

// WORK-17: a path that names a folder, also with a trailing `/`, is no file, and a file in it does
// not stand for it; a path that git finds in another spelling is the file.
#[test]
fn a_folder_is_no_file_at_a_base() {
    let d = repo("folder");
    std_fs::create_dir_all(d.join("sub/deep")).unwrap();
    std_fs::write(d.join("sub/deep/d.md"), "# d\n").unwrap();
    std_fs::create_dir_all(d.join("one/x")).unwrap();
    std_fs::write(d.join("one/o.md"), "# o\n").unwrap();
    std_fs::write(d.join("one/x/x.md"), "# x\n").unwrap();
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "deep"]);
    for spelling in ["sub/deep/d.md", "./sub/deep/d.md", "sub//deep/d.md"] {
        assert_eq!(
            file_at(&d, "HEAD", spelling),
            Ok(Some("# d\n".into())),
            "{spelling}"
        );
    }
    for folder in [
        "sub/deep/",
        "sub/deep",
        "sub/",
        "sub/deep/.",
        "one/x/..",
        "sub/deep/d.md/..",
        ".",
        "..",
    ] {
        assert_eq!(file_at(&d, "HEAD", folder), Ok(None), "{folder}");
    }
    let _ = std_fs::remove_dir_all(&d);
}

// WORK-17: a tree that lists a path twice, which git can hold, is not read: no guess of the file.
#[test]
fn a_path_listed_twice_is_not_read() {
    let d = repo("twice");
    let blob = out(&d, &["rev-parse", "HEAD:a.md"]).trim().to_string();
    let tree = process::Command::new("git")
        .arg("mktree")
        .current_dir(&d)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child.stdin.take().unwrap().write_all(
                format!("100644 blob {blob}\ta.md\n100644 blob {blob}\ta.md\n").as_bytes(),
            )?;
            child.wait_with_output()
        });
    let tree = String::from_utf8_lossy(&tree.unwrap().stdout)
        .trim()
        .to_string();
    assert!(
        file_at(&d, &tree, "a.md").is_err_and(|e| e.contains("2 entries")),
        "{:?}",
        file_at(&d, &tree, "a.md")
    );
    let _ = std_fs::remove_dir_all(&d);
}

// WORK-17: a link at the base is no file: its target is not its text, and a link to a folder is no
// file either; both are not read.
#[cfg(unix)]
#[test]
fn a_link_at_the_base_is_not_read() {
    let d = repo("link");
    std_fs::create_dir_all(d.join("sub")).unwrap();
    std_fs::write(d.join("sub/s.md"), "# s\n").unwrap();
    unix_fs::symlink("a.md", d.join("link.md")).unwrap();
    unix_fs::symlink("sub", d.join("linkdir")).unwrap();
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "links"]);
    for link in ["link.md", "linkdir"] {
        assert!(
            file_at(&d, "HEAD", link).is_err_and(|e| e == "a link at the base"),
            "{link}: {:?}",
            file_at(&d, "HEAD", link)
        );
        let read = read_head(&d, link);
        assert!(read.text.is_none(), "{link}: {read:?}");
        assert_eq!(
            read.said.unread.as_deref(),
            Some("a link at the base"),
            "{link}"
        );
    }
    let _ = std_fs::remove_dir_all(&d);
}

// ADR 0043, COMP-6: a command of the base window answers with the answer of the window only.
const _: fn(base_git::Cmd) -> base_git::Answer = super::perform;
