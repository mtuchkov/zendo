//! Git for the base of the worktree changed view and of the delta, in real git repositories
//! (FILES-91 to FILES-97, FILES-128, WORK-14; ADR 0049, Tests: a test that starts a program is in
//! the root `tests/`).
use std::os::unix::fs as unix_fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::{env, fs as std_fs, process};
use zendo::core::app;
use zendo::core::docs;
use zendo::core::shared::base_git::{Found, Unfetched};
use zendo::core::shared::tree::base::{AtBase, BaseSaid, Rev};
use zendo::core::shared::tree::worktree;
use zendo::runtime::docs::tree_git;
use zendo::runtime::docs::tree_git_base::{self, branches, check, fetch};
use zendo::runtime::docs::tree_git_read::{read_at, read_head};
use zendo::runtime::perform;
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
    let id = out(&d, &["rev-parse", "main"]).trim().to_string();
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
        assert_eq!(fetch(&d, name), Err(Unfetched::Invalid), "{name}");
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
        tree_git::default_base(&d.join(".worktrees/1")),
        Ok(Some("main"))
    );
    assert_eq!(
        tree_git::default_base(&d),
        Ok(Some("main")),
        "no origin/main"
    );
    git(&d, &["update-ref", "refs/remotes/origin/main", "main"]);
    assert_eq!(tree_git::default_base(&d), Ok(Some("origin/main")));
    assert_eq!(
        tree_git::default_base(&d.join(".worktrees/1")),
        Ok(Some("main")),
        "a worktree keeps main"
    );
    let names = |c: Vec<worktree::Change>| {
        c.into_iter()
            .map(|c| c.rel.display().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        names(tree_git::changes(&d.join(".worktrees/1"), None).unwrap()),
        ["a.md"]
    );
    let _ = std_fs::remove_dir_all(&d);
}

// FILES-97: a worktree of a repository with no local branch `main` counts from `origin/main`, also
// in the recap and in the delta (FILES-28, WORK-14). FILES-128: with neither branch, the view and
// the delta say what is missing and how to choose a base, not an error of git.
#[test]
fn no_local_main_counts_from_origin_main_and_none_says_what_is_missing() {
    let d = repo("no-main");
    let wt = d.join(".worktrees/1");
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
    git(&d, &["update-ref", "refs/remotes/origin/main", "main"]);
    git(&d, &["branch", "-D", "-q", "main"]);
    let names = |c: Vec<worktree::Change>| {
        c.into_iter()
            .map(|c| c.rel.display().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(names(tree_git::changes(&wt, None).unwrap()), ["a.md"]);
    assert!(tree_git::diff(&wt, 100_000, None).contains("+topic"));
    let read = read_at(&wt, "a.md", &Rev::MergeBase(None));
    assert_eq!(read.text.as_deref(), Some("# a\n"));
    assert_eq!(read.said.base.as_deref(), Some("origin/main"));
    git(&d, &["update-ref", "-d", "refs/remotes/origin/main"]);
    let says = |e: &str| e.contains("no main and no origin/main") && e.contains("choose a base");
    for dir in [&wt, &d] {
        let e = tree_git::changes(dir, None).unwrap_err();
        assert!(says(&e), "{e}");
    }
    let missing = read_at(&wt, "a.md", &Rev::MergeBase(None)).said.missing;
    assert!(missing.as_deref().is_some_and(says), "{missing:?}");
    let _ = std_fs::remove_dir_all(&d);
}

// FILES-128, FAIL-6: a folder of no repository and a folder that is gone give the error of git, not
// the text of a repository without `main` and `origin/main`.
#[test]
fn a_failure_of_git_is_no_missing_default_base() {
    let d = folder("no-repo");
    let gone = d.join("gone");
    for dir in [&d, &gone] {
        let e = tree_git::changes(dir, None).unwrap_err();
        assert!(
            !e.is_empty() && !e.contains("no main and no origin/main"),
            "{e}"
        );
        assert!(tree_git::default_base(dir).is_err(), "{}", dir.display());
    }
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
    assert!(
        matches!(&failed, Unfetched::Error(e) if e.contains("nowhere")),
        "the error of git: {failed:?}"
    );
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
        names(tree_git::changes(&d, Some("main")).unwrap()),
        ["a.md"]
    );
    assert!(
        tree_git::changes(&d, Some("topic")).unwrap().is_empty(),
        "no change against its own branch"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// FILES-100: the recap of the worktree diffs against the chosen base too.
#[test]
fn the_recap_diff_counts_from_the_chosen_branch() {
    let d = repo("recap");
    assert!(tree_git::diff(&d, 100_000, Some("refs/heads/main")).contains("+topic"));
    assert!(tree_git::diff(&d, 100_000, Some("refs/heads/topic")).is_empty());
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
    // A chosen base that is gone: git fails for it, and its reason comes without `fatal: `.
    let read = read_at(&d, "a.md", &Rev::MergeBase(Some("gone".into())));
    assert_eq!(
        read.text.as_deref(),
        Some("# a\n\ntopic\n"),
        "the text of HEAD"
    );
    assert!(
        read.said
            .missing
            .as_deref()
            .is_some_and(|m| m.contains("gone") && !m.starts_with("fatal")),
        "{read:?}"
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

// WORK-17: a folder of a checkout that is gone says so in a short reason, without its path.
#[test]
fn a_gone_folder_has_a_short_reason() {
    let top = folder("gone-reason");
    let d = top.join("a/very/long/path/of/a/checkout/that/is/gone/now/for/good");
    let why = read_head(&d, "a.md").said.unread.expect("not read");
    assert_eq!(why, "the folder of the checkout is not there");
    let _ = std_fs::remove_dir_all(&top);
}

// FILES-93, ADR 0043, COMP-6: the check of a name answers the base window with the name and the
// folder that it asked about, in the message of the window with no wrap; the arm of `perform`
// wraps it once into the message of the root.
#[test]
fn a_check_answers_the_base_window() {
    use zendo::core::shared::base_git::{Answer, Cmd};
    let d = repo("perform-check");
    let answer = tree_git_base::perform(Cmd::Check {
        root: d.clone(),
        dir: ".".into(),
        name: "main".into(),
    });
    assert!(
        matches!(&answer, Answer::Checked { dir, name, found: Found::Commit(full) } if *dir == Path::new(".") && name == "main" && full == "refs/heads/main"),
        "{answer:?}"
    );
    let check = app::Cmd::docs(docs::Cmd::Base(Cmd::Check {
        root: d.clone(),
        dir: ".".into(),
        name: "main".into(),
    }));
    let wrapped = perform::perform(check, &perform::Context::default());
    assert!(
        matches!(
            &wrapped[..],
            [app::Msg::Docs(docs::News::Base(Answer::Checked {
                found: Found::Commit(_),
                ..
            }))]
        ),
        "{wrapped:?}"
    );
    let _ = std_fs::remove_dir_all(&d);
}

/// The text of `rel` at git HEAD of `d` as the read of the delta gives it, and why it is not read.
fn at_head(d: &Path, rel: &str) -> (Option<String>, Option<String>) {
    let read = read_head(d, rel);
    (read.text, read.said.unread)
}

// WORK-17: a path is read as it is, never as a pattern of git: `:a.md` is its own file beside
// `a.md`, and a name that looks like magic of git is a new file, not an error.
#[test]
fn a_path_is_read_as_it_is() {
    let d = repo("literal");
    std_fs::write(d.join(":a.md"), "colon\n").unwrap();
    git(&d, &["add", "-A"]);
    git(&d, &["commit", "-q", "-m", "colon"]);
    assert_eq!(at_head(&d, ":a.md"), (Some("colon\n".into()), None));
    assert_eq!(at_head(&d, "a.md"), (Some("# a\n\ntopic\n".into()), None));
    for name in [":(glob)y", ":!x", ":/a.md"] {
        assert_eq!(at_head(&d, name), (None, None), "{name}");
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
            at_head(&d, spelling),
            (Some("# d\n".into()), None),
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
        assert_eq!(at_head(&d, folder), (None, None), "{folder}");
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
    // HEAD is a commit of that tree: the read of the delta reads it.
    let commit = out(&d, &["commit-tree", &tree, "-m", "twice"]);
    git(&d, &["update-ref", "HEAD", commit.trim()]);
    let (text, unread) = at_head(&d, "a.md");
    assert!(
        text.is_none() && unread.as_deref() == Some("git listed 2 entries for a.md"),
        "{unread:?}"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// WORK-17: a link at the base is no file: its target is not its text, and a link to a folder is no
// file either; both are not read.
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
