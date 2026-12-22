use super::{Limits, Path, PathBuf, git_dir, is_repo, root_within};
use crate::runtime::test_folder;
use std::ffi::OsStr;
#[cfg(unix)]
use std::os::unix::fs as unix_fs;
use std::{env, fs as std_fs};

/// A folder of the test `name`, empty: what an interrupted earlier run left is removed.
fn scratch(name: &str) -> PathBuf {
    let d =
        test_folder::own(env::temp_dir().join(format!("zendo-repo-{name}-{}", test_folder::tag())));
    let _ = std_fs::remove_dir_all(&d);
    std_fs::create_dir_all(&d).unwrap();
    d.canonicalize().unwrap()
}

/// Make `dir` a git repository as git sees one, with no program: a `.git` folder with `HEAD`,
/// `objects` and `refs` (ZENDO-8).
pub(crate) fn make_repo(dir: &Path) {
    let git = dir.join(".git");
    std_fs::create_dir_all(git.join("objects")).unwrap();
    std_fs::create_dir_all(git.join("refs")).unwrap();
    std_fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
}

/// The limits of a test: no folder above `ceiling` is read, so the folders that other programs
/// share do not change the result.
fn below(ceiling: &Path) -> Limits {
    Limits {
        ceilings: vec![ceiling.to_path_buf()],
        across_filesystems: false,
    }
}

// ZENDO-8: a `.git` folder with `HEAD`, `objects` and `refs` makes a repository.
#[test]
fn a_git_directory_makes_a_repository() {
    let d = scratch("valid");
    make_repo(&d);
    assert!(is_repo(&d));
    assert_eq!(git_dir(&d), Some(d.join(".git")));
    let _ = std_fs::remove_dir_all(&d);
}

// ZENDO-8: an empty `.git` folder, and one that lacks a part, make no repository: git does not
// take them either.
#[test]
fn an_empty_git_folder_is_no_repository() {
    let d = scratch("empty");
    std_fs::create_dir_all(d.join(".git")).unwrap();
    assert!(!is_repo(&d), "an empty `.git`");
    for missing in ["HEAD", "objects", "refs"] {
        let r = d.join(missing);
        make_repo(&r);
        let part = r.join(".git").join(missing);
        if part.is_dir() {
            std_fs::remove_dir_all(&part).unwrap()
        } else {
            std_fs::remove_file(&part).unwrap()
        }
        assert!(!is_repo(&r), "without {missing}");
    }
    assert!(!is_repo(&d.join("nothing")), "no `.git`");
    let r = d.join("head");
    make_repo(&r);
    for (head, want) in [
        ("", false),
        ("main\n", false),
        ("ref: heads/main\n", false),
        ("ref: refs/heads/main\n", true),
        ("0123456789abcdef0123456789abcdef01234567\n", true),
    ] {
        std_fs::write(r.join(".git/HEAD"), head).unwrap();
        assert_eq!(is_repo(&r), want, "HEAD {head:?}");
    }
    let _ = std_fs::remove_dir_all(&d);
}

// ZENDO-8: a `.git` file that names a git directory makes a repository, as in a worktree, whose
// git directory has `objects` and `refs` in the common directory; a file that names nothing does not.
#[test]
fn a_git_file_that_names_a_git_directory_makes_a_repository() {
    let d = scratch("file");
    let (main, tree) = (d.join("main"), d.join("tree"));
    make_repo(&main);
    let own = main.join(".git/worktrees/tree");
    std_fs::create_dir_all(&own).unwrap();
    std_fs::write(own.join("HEAD"), "ref: refs/heads/topic\n").unwrap();
    std_fs::write(own.join("commondir"), "../..\n").unwrap();
    std_fs::create_dir_all(&tree).unwrap();
    std_fs::write(tree.join(".git"), format!("gitdir: {}\n", own.display())).unwrap();
    assert_eq!(git_dir(&tree), Some(own));
    let rel = d.join("rel");
    std_fs::create_dir_all(&rel).unwrap();
    std_fs::write(rel.join(".git"), "gitdir: ../main/.git\n").unwrap();
    assert!(is_repo(&rel), "a path from the folder of the file");
    let bad = d.join("bad");
    std_fs::create_dir_all(&bad).unwrap();
    std_fs::write(bad.join(".git"), "gitdir: ../nowhere\n").unwrap();
    assert!(!is_repo(&bad), "the file names no git directory");
    std_fs::write(bad.join(".git"), "not a git file\n").unwrap();
    assert!(!is_repo(&bad), "the file is no git file");
    let _ = std_fs::remove_dir_all(&d);
}

// ZENDO-9: the repository of a folder is the nearest repository at or above it; a folder with an
// empty `.git` between them is passed.
#[test]
fn the_root_is_the_nearest_repository_above() {
    let d = scratch("nearest");
    make_repo(&d.join("a"));
    make_repo(&d.join("a/b/c"));
    std_fs::create_dir_all(d.join("a/b/c/d/e/.git")).unwrap();
    let limits = below(&d);
    assert_eq!(
        root_within(&d.join("a/b/c/d/e"), &limits),
        Some(d.join("a/b/c")),
        "the empty `.git` of e is passed"
    );
    assert_eq!(
        root_within(&d.join("a/b/c"), &limits),
        Some(d.join("a/b/c")),
        "the folder itself"
    );
    assert_eq!(root_within(&d.join("a/b"), &limits), Some(d.join("a")));
    let _ = std_fs::remove_dir_all(&d);
}

// ZENDO-9: the search does not look in a folder of `GIT_CEILING_DIRECTORIES`, nor above it; the
// start folder is read also when it is such a folder, as git does.
#[test]
fn the_search_stops_below_a_ceiling() {
    let d = scratch("ceiling");
    make_repo(&d);
    std_fs::create_dir_all(d.join("a/b")).unwrap();
    assert_eq!(
        root_within(&d.join("a/b"), &below(&d.join("a"))),
        None,
        "a is not read, nor the repository above it"
    );
    assert_eq!(
        root_within(&d.join("a/b"), &below(&d)),
        None,
        "the ceiling itself is not read"
    );
    assert_eq!(
        root_within(&d, &below(&d)),
        Some(d.clone()),
        "the start folder is read"
    );
    assert_eq!(
        root_within(&d.join("a/b"), &below(&d.join("other"))),
        Some(d.clone()),
        "a ceiling that is not above"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// ZENDO-9: `GIT_CEILING_DIRECTORIES` is a list of absolute paths with `:` between them, and
// `GIT_DISCOVERY_ACROSS_FILESYSTEM` is a boolean of git.
#[test]
fn the_limits_come_from_the_variables_of_git() {
    let l = Limits::parse(Some(OsStr::new("/nowhere/a:relative:/nowhere/b/")), None);
    assert_eq!(
        l.ceilings,
        [PathBuf::from("/nowhere/a"), PathBuf::from("/nowhere/b/")],
        "only absolute paths"
    );
    assert!(
        !l.across_filesystems,
        "not set: the search stays on one file system"
    );
    assert_eq!(Limits::parse(None, None), Limits::default());
    for (value, want) in [
        ("true", true),
        ("1", true),
        ("yes", true),
        ("ON", true),
        ("false", false),
        ("0", false),
        ("", false),
    ] {
        assert_eq!(
            Limits::parse(None, Some(OsStr::new(value))).across_filesystems,
            want,
            "{value:?}"
        );
    }
}

// ZENDO-9: a ceiling that is a link counts as the folder that it names; after an empty entry of the
// list, git does not resolve the links, and zendo does not either.
#[cfg(unix)]
#[test]
fn a_ceiling_that_is_a_link_is_resolved() {
    let d = scratch("link");
    make_repo(&d);
    std_fs::create_dir_all(d.join("a/b")).unwrap();
    unix_fs::symlink(d.join("a"), d.join("link")).unwrap();
    let list = |s: String| Limits::parse(Some(OsStr::new(&s)), None);
    assert_eq!(
        root_within(&d.join("a/b"), &list(d.join("link").display().to_string())),
        None,
        "the link names a"
    );
    assert_eq!(
        root_within(
            &d.join("a/b"),
            &list(format!(":{}", d.join("link").display()))
        ),
        Some(d.clone()),
        "not resolved after an empty entry"
    );
    let _ = std_fs::remove_dir_all(&d);
}
