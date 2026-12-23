//! Git for the base of the worktree changed view and of the delta, in real git repositories (FILES-91 to FILES-97, WORK-14).
use super::super::tree_git_read::{file_at, file_in, read_at, read_head};
use super::{Found, Path, branches, check, fetch};
use crate::core::app;
use crate::core::docs::base_pick;
use crate::core::shared::tree::base::{AtBase, BaseSaid, Rev};
use crate::core::shared::tree::worktree;
use crate::runtime::perform;
use crate::runtime::test_folder;
use std::ffi::OsStr;
#[cfg(unix)]
use std::os::unix::fs as unix_fs;
use std::path::PathBuf;
use std::process::Stdio;
use std::{env, fs as std_fs, process};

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

// FILES-91, FILES-92: the window lists the local branches.
#[test]
fn the_local_branches_are_listed() {
    let d = repo("list");
    assert_eq!(branches(&d).unwrap(), ["main", "topic"]);
    let _ = std_fs::remove_dir_all(&d);
}

// FILES-93, FILES-94: a local branch, a ref of a remote and a tag name a commit, as their full
// ref; a valid branch name that names none can come from origin.
#[test]
fn a_name_is_a_branch_or_a_missing_branch() {
    let d = repo("check");
    git(&d, &["update-ref", "refs/remotes/origin/main", "main"]);
    git(&d, &["tag", "-a", "-m", "v", "v1", "main"]);
    assert_eq!(check(&d, "main"), Found::Commit("refs/heads/main".into()));
    assert_eq!(
        check(&d, "origin/main"),
        Found::Commit("refs/remotes/origin/main".into())
    );
    assert_eq!(check(&d, "v1"), Found::Commit("refs/tags/v1".into()));
    assert_eq!(check(&d, "elsewhere"), Found::Missing);
    assert_eq!(
        check(&d, "abc123"),
        Found::Missing,
        "a short hex is a valid branch name"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// FILES-99: an option of git, a name that is no valid branch name, a rev expression and a full
// commit id are no branch: no check of a commit and no fetch.
#[test]
fn a_rev_expression_or_an_invalid_name_is_no_branch() {
    let d = repo("invalid");
    let id = super::super::tree_git::base(&d, Some("main")).unwrap();
    for name in [
        "-x",
        "a..b",
        "HEAD~1",
        "HEAD",
        "@{-1}",
        "main^",
        id.as_str(),
        "",
    ] {
        assert_eq!(check(&d, name), Found::Invalid, "{name}");
        assert!(
            fetch(&d, name).is_err_and(|e| e.contains("not a branch")),
            "{name}"
        );
    }
    let _ = std_fs::remove_dir_all(&d);
}

// FILES-97: with no choice, a worktree counts from `main`, and the main checkout from `origin/main`
// where it is there, else from `main` (FILES-81).
#[test]
fn no_choice_counts_from_main_or_origin_main() {
    let d = repo("default");
    git(
        &d,
        &[
            "worktree",
            "add",
            "-q",
            ".worktrees/1",
            "-b",
            "agent",
            "topic",
        ],
    );
    assert_eq!(
        super::super::tree_git::default_base(&d.join(".worktrees/1")),
        "main"
    );
    assert_eq!(
        super::super::tree_git::default_base(&d),
        "main",
        "no origin/main"
    );
    git(&d, &["update-ref", "refs/remotes/origin/main", "main"]);
    assert_eq!(super::super::tree_git::default_base(&d), "origin/main");
    assert_eq!(
        super::super::tree_git::default_base(&d.join(".worktrees/1")),
        "main",
        "a worktree keeps main"
    );
    let names = |c: Vec<worktree::Change>| {
        c.into_iter()
            .map(|c| c.rel.display().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(super::super::tree_git::changes(&d.join(".worktrees/1"), None).unwrap()),
        ["a.md"]
    );
    let _ = std_fs::remove_dir_all(&d);
}

// FILES-94: a branch that only `origin` has is fetched into a local branch of the same name.
// FILES-98: the fetch changes no file of the checkout, no other branch, and brings no tag.
// FILES-95: a branch that `origin` does not have either gives the error of git.
#[test]
fn a_branch_of_origin_is_fetched_into_a_local_branch() {
    let d = folder("fetch");
    let origin = d.join("origin");
    let clone = d.join("clone");
    std_fs::create_dir_all(&origin).unwrap();
    git(&origin, &["init", "-q", "-b", "main"]);
    std_fs::write(origin.join("a.md"), "# a\n").unwrap();
    git(&origin, &["add", "."]);
    git(&origin, &["commit", "-q", "-m", "one"]);
    git(&d, &["clone", "-q", "origin", "clone"]);
    git(&origin, &["checkout", "-q", "-b", "far"]);
    std_fs::write(origin.join("far.md"), "# far\n").unwrap();
    git(&origin, &["add", "."]);
    git(&origin, &["commit", "-q", "-m", "far"]);
    git(&origin, &["tag", "t-far"]);
    git(&origin, &["checkout", "-q", "main"]);
    std_fs::write(origin.join("a.md"), "# a\n\nmoved on\n").unwrap();
    git(&origin, &["commit", "-q", "-am", "main moves"]);
    std_fs::write(clone.join("a.md"), "# a\n\nmine, not committed\n").unwrap();
    let refs = |dir: &Path| out(dir, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let before = refs(&clone);
    assert_eq!(check(&clone, "far"), Found::Missing);
    fetch(&clone, "far").unwrap();
    assert_eq!(check(&clone, "far"), Found::Commit("refs/heads/far".into()));
    let after = refs(&clone);
    let new: Vec<&str> = after
        .lines()
        .filter(|l| !before.lines().any(|b| b == *l))
        .collect();
    assert_eq!(new.len(), 1, "only the new branch: {new:?}");
    assert!(new[0].starts_with("refs/heads/far "), "{new:?}");
    assert!(
        before.lines().all(|b| after.lines().any(|l| l == b)),
        "no other ref moved: {after}"
    );
    assert!(!after.contains("refs/tags/"), "no tag came: {after}");
    assert_eq!(
        std_fs::read_to_string(clone.join("a.md")).unwrap(),
        "# a\n\nmine, not committed\n"
    );
    assert!(
        !clone.join("far.md").exists(),
        "the checkout keeps its files"
    );
    assert!(!clone.join(".git/FETCH_HEAD").exists(), "no FETCH_HEAD");
    let failed = fetch(&clone, "nowhere").unwrap_err();
    assert!(failed.contains("nowhere"), "the error of git: {failed}");
    let _ = std_fs::remove_dir_all(&d);
}

// FILES-93: the changes count from the merge base of HEAD and the chosen branch.
#[test]
fn the_changes_count_from_the_chosen_branch() {
    let d = repo("changes");
    let names = |c: Vec<worktree::Change>| {
        c.into_iter()
            .map(|c| c.rel.display().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(super::super::tree_git::changes(&d, Some("main")).unwrap()),
        ["a.md"]
    );
    assert!(
        super::super::tree_git::changes(&d, Some("topic"))
            .unwrap()
            .is_empty(),
        "no change against its own branch"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// FILES-100: the recap of the worktree diffs against the chosen base too.
#[test]
fn the_recap_diff_counts_from_the_chosen_branch() {
    let d = repo("recap");
    assert!(super::super::tree_git::diff(&d, 100_000, Some("refs/heads/main")).contains("+topic"));
    assert!(super::super::tree_git::diff(&d, 100_000, Some("refs/heads/topic")).is_empty());
    let _ = std_fs::remove_dir_all(&d);
}

// WORK-14, WORK-15: the text of a file at the merge base of HEAD and the base, with the name of
// the base; WORK-6: at a branch. A commit without the file gives no text.
#[test]
fn the_text_at_the_base_is_read() {
    let d = repo("text");
    let at = |rev: Rev| read_at(&d, "a.md", &rev);
    let text = |rev: Rev| at(rev).text;
    assert_eq!(
        text(Rev::MergeBase(Some("refs/heads/main".into()))).as_deref(),
        Some("# a\n")
    );
    assert_eq!(
        text(Rev::MergeBase(Some("topic".into()))).as_deref(),
        Some("# a\n\ntopic\n")
    );
    let default = at(Rev::MergeBase(None));
    assert_eq!(default.text.as_deref(), Some("# a\n"));
    assert_eq!(
        default.said,
        BaseSaid {
            base: Some("main".into()),
            missing: None,
            unread: None
        },
        "the default base: main"
    );
    assert_eq!(text(Rev::Branch("main".into())).as_deref(), Some("# a\n"));
    let none = read_at(&d, "nowhere.md", &Rev::MergeBase(None));
    assert_eq!(
        none,
        AtBase {
            text: None,
            said: BaseSaid {
                base: Some("main".into()),
                missing: None,
                unread: None
            }
        },
        "no file at the base"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// WORK-15, WORK-17: a branch of a base that the repository does not have is not read, with why;
// only a commit that is there without the file gives a new file.
#[test]
fn a_base_branch_that_is_not_there_is_not_read() {
    let d = repo("no-origin");
    let read = read_at(&d, "a.md", &Rev::Branch("origin/main".into()));
    assert_eq!(read.text, None);
    assert!(
        read.said
            .unread
            .as_deref()
            .is_some_and(|why| why.contains("origin/main")),
        "{read:?}"
    );
    let new = read_at(&d, "new.md", &Rev::Branch("main".into()));
    assert_eq!((new.text, new.said.unread), (None, None), "a new file");
    let _ = std_fs::remove_dir_all(&d);
}

// WORK-17: with no base to find, the text is that of git HEAD, and the answer says why.
#[test]
fn a_missing_base_gives_the_text_of_head() {
    let d = repo("missing");
    git(&d, &["branch", "-m", "main", "trunk"]);
    let read = read_at(&d, "a.md", &Rev::MergeBase(None));
    assert_eq!(
        read.text.as_deref(),
        Some("# a\n\ntopic\n"),
        "the text of HEAD"
    );
    assert!(
        read.said
            .missing
            .as_deref()
            .is_some_and(|m| m.contains("main") && !m.starts_with("fatal")),
        "{read:?}"
    );
    let _ = std_fs::remove_dir_all(&d);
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

// WORK-17: in place of a missing base, a broken object at git HEAD is not read; only a HEAD with no
// commit or without the file gives a new file.
#[test]
fn the_head_in_place_of_the_base_is_read_with_care() {
    let d = repo("head-broken");
    git(&d, &["branch", "-m", "main", "trunk"]);
    let none = read_at(&d, "nowhere.md", &Rev::MergeBase(None));
    assert_eq!(
        (none.text, none.said.unread),
        (None, None),
        "not at HEAD: a new file"
    );
    let blob = out(&d, &["rev-parse", "HEAD:a.md"]).trim().to_string();
    let object = d.join(".git/objects").join(&blob[..2]).join(&blob[2..]);
    let _ = std_fs::remove_file(&object);
    std_fs::write(&object, "not an object").unwrap();
    let read = read_at(&d, "a.md", &Rev::MergeBase(None));
    assert!(
        read.text.is_none() && read.said.unread.is_some(),
        "{read:?}"
    );
    let empty = folder("head-empty");
    git(&empty, &["init", "-q", "-b", "main"]);
    let unborn = read_at(&empty, "a.md", &Rev::MergeBase(None));
    assert_eq!(
        (unborn.text, unborn.said.unread),
        (None, None),
        "no commit yet: a new file"
    );
    let _ = std_fs::remove_dir_all(&d);
    let _ = std_fs::remove_dir_all(&empty);
}

// FILES-95, FILES-99: when git itself fails, the check says so, not that the name is no branch or
// that origin may have it. A folder that is not there fails wherever the temporary folder is.
#[test]
fn a_failure_of_git_is_an_error_of_the_check() {
    let d = folder("no-folder").join("not-there");
    assert!(
        matches!(check(&d, "main"), Found::Error(_)),
        "{:?}",
        check(&d, "main")
    );
    let read = read_at(&d, "a.md", &Rev::Branch("main".into()));
    assert!(
        read.text.is_none()
            && read
                .said
                .unread
                .as_deref()
                .is_some_and(|e| !e.contains("no branch")),
        "{read:?}"
    );
    let _ = std_fs::remove_dir_all(d.parent().unwrap());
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

// WORK-15, WORK-17: git HEAD of a checkout: a path that HEAD does not have, or a HEAD with no
// commit, is a new file; a broken object or a folder that is not there is not read, with why; a
// missing base of the worktree in a folder that is not there is not read either.
#[test]
fn the_head_is_read_with_the_rules_of_a_base() {
    let d = repo("head");
    assert_eq!(
        read_head(&d, "a.md").text.as_deref(),
        Some("# a\n\ntopic\n")
    );
    let new = read_head(&d, "nowhere.md");
    assert_eq!((new.text, new.said.unread), (None, None));
    let gone = d.join("gone");
    let read = read_head(&gone, "a.md");
    assert!(
        read.text.is_none() && read.said.unread.is_some(),
        "{read:?}"
    );
    let read = read_at(&gone, "a.md", &Rev::MergeBase(None));
    assert!(
        read.text.is_none() && read.said.unread.is_some(),
        "a missing base in a folder that is not there: {read:?}"
    );
    let blob = out(&d, &["rev-parse", "HEAD:a.md"]).trim().to_string();
    let object = d.join(".git/objects").join(&blob[..2]).join(&blob[2..]);
    let _ = std_fs::remove_file(&object);
    std_fs::write(&object, "not an object").unwrap();
    let read = read_head(&d, "a.md");
    assert!(
        read.text.is_none() && read.said.unread.is_some(),
        "{read:?}"
    );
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

// WORK-17: a folder of a checkout that is gone says so in a short reason, without its path.
#[test]
fn a_gone_folder_has_a_short_reason() {
    let top = folder("gone-reason");
    let d = top.join("a/very/long/path/of/a/checkout/that/is/gone/now/for/good");
    let why = read_head(&d, "a.md").said.unread.expect("not read");
    assert_eq!(why, "the folder of the checkout is not there");
    let _ = std_fs::remove_dir_all(&top);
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

// FILES-93, ADR 0043, COMP-6: the check of a name answers the base window with the name and the
// folder that it asked about, in the message of the window with no wrap; the arm of `perform`
// wraps it once into the message of the root.
#[test]
fn a_check_answers_the_base_window() {
    use base_pick::{Answer, Cmd, Msg};
    let d = repo("perform-check");
    let answer = super::perform(Cmd::Check {
        root: d.clone(),
        dir: ".".into(),
        name: "main".into(),
    });
    assert!(
        matches!(&answer, Msg::Answer(Answer::Checked { dir, name, found: Found::Commit(full) }) if *dir == Path::new(".") && name == "main" && full == "refs/heads/main"),
        "{answer:?}"
    );
    let check = app::Cmd::Base(Cmd::Check {
        root: d.clone(),
        dir: ".".into(),
        name: "main".into(),
    });
    let wrapped = perform::perform(check, &perform::Context::default());
    assert!(
        matches!(
            &wrapped[..],
            [app::Msg::Base(Msg::Answer(Answer::Checked {
                found: Found::Commit(_),
                ..
            }))]
        ),
        "{wrapped:?}"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// ADR 0043, COMP-6: a command of the base window answers with the message of the window only.
const _: fn(base_pick::Cmd) -> base_pick::Msg = super::perform;
