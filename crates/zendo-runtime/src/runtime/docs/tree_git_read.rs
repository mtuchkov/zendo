//! The texts of the bases of the delta: at a branch, at the merge base of the worktree, or at git
//! HEAD, with what the base was or why it was not read (WORK-6, WORK-14 to WORK-17).
use super::tree_git::Unbased;
use super::tree_git_base::{LIMIT, asks, check};
use super::tree_git_submodule::GITLINK;
use super::{tree_git, tree_git_submodule};
use crate::core::shared::base_git::Found;
use crate::core::shared::tree::base::{AtBase, BaseSaid, Rev};
use crate::repo;
use crate::setup::sync;
use crate::text::{git_ref, worktree};
use std::ffi::OsStr;
use std::path::Path;

/// The text of the file `rel`, from the root, at `rev` in its checkout (WORK-6, WORK-14).
pub fn at_base(root: &Path, rel: &str, rev: &Rev) -> AtBase {
    match worktree::split(rel) {
        Some((wt, rest)) => read_at(&root.join(wt), rest, rev),
        None => read_at(root, rel, rev),
    }
}

/// The text of the file `rel` of the checkout `dir` at `rev`. A branch that is not there is not
/// read, with why; only a commit that is there without the file gives no text, a new file. With no
/// merge base to find, the text of git HEAD, and why (WORK-15, WORK-17).
pub fn read_at(dir: &Path, rel: &str, rev: &Rev) -> AtBase {
    let said = |name: &str, missing: Option<String>| BaseSaid {
        base: Some(git_ref::short(name).to_string()),
        missing,
        unread: None,
        main_from_origin: None,
    };
    // A commit that is there: its file, none for a new file, or why git could not read it.
    let at = |commit: &str, name: &str| match file_at(dir, commit, rel) {
        Ok(text) => AtBase {
            text,
            said: said(name, None),
        },
        Err(e) => AtBase {
            text: None,
            said: BaseSaid {
                unread: Some(reason(&e)),
                ..said(name, None)
            },
        },
    };
    let unread = |name: &str, why: String| AtBase {
        text: None,
        said: BaseSaid {
            unread: Some(why),
            ..said(name, None)
        },
    };
    match rev {
        Rev::Branch(name) => match check(dir, name) {
            Found::Commit(full) => at(&full, name),
            Found::Error(e) => unread(name, reason(&e)),
            Found::Missing | Found::Invalid => unread(name, format!("no branch {name}")),
        },
        Rev::MergeBase(to) => merge_base_text(dir, rel, to.as_deref(), at),
    }
}

/// The text of the file `rel` of the checkout `dir` at the merge base of `HEAD` and the base `to`
/// (none: the default), read by `at`. With no merge base to find, the text of git HEAD, and why
/// (WORK-17): the words of zendo whole, the error of git in short; and the checkout whose `main`
/// can come from `origin/main` (FILES-128, FILES-147).
fn merge_base_text(
    dir: &Path,
    rel: &str,
    to: Option<&str>,
    at: impl Fn(&str, &str) -> AtBase,
) -> AtBase {
    let named = tree_git::base_name(dir, to);
    let name = tree_git::shown(&named);
    let from_origin = named == Err(Unbased::MainFromOrigin);
    let commit = match named {
        Ok(to) => tree_git::base(dir, Some(&to)).map_err(|e| reason(&e)),
        Err(Unbased::Git(e)) => Err(reason(&e)),
        Err(unbased) => Err(unbased.text()),
    };
    match commit {
        Ok(commit) => at(&commit, &name),
        // WORK-17: git HEAD in place of the base.
        Err(why) => {
            let head = read_head(dir, rel);
            AtBase {
                text: head.text,
                said: BaseSaid {
                    base: Some(git_ref::short(&name).to_string()),
                    missing: Some(why),
                    unread: head.said.unread,
                    main_from_origin: from_origin.then(|| dir.to_path_buf()),
                },
            }
        }
    }
}

/// The text of the file `rel`, from the root, at git HEAD of its checkout (WORK-15, WORK-17).
pub fn at_head(root: &Path, rel: &str) -> AtBase {
    match worktree::split(rel) {
        Some((wt, rest)) => read_head(&root.join(wt), rest),
        None => read_head(root, rel),
    }
}

/// The text of the file `rel` of the checkout `dir` at git HEAD: none for a new file, when HEAD has
/// no such path or no commit yet, or the folder is in no repository; else not read, with why, as
/// for a folder that is not there or a broken object (WORK-15, WORK-17).
pub fn read_head(dir: &Path, rel: &str) -> AtBase {
    let unread = |why: String| AtBase {
        text: None,
        said: BaseSaid {
            unread: Some(why),
            ..BaseSaid::default()
        },
    };
    if !dir.is_dir() {
        return unread(reason("the folder of the checkout is not there"));
    }
    let head = match repo::root(dir) {
        Some(_) => asks(dir, &["rev-parse", "--verify", "-q", "HEAD^{commit}"]),
        None => Ok(false),
    };
    match head.and_then(|commit| {
        if commit {
            file_at(dir, "HEAD", rel)
        } else {
            Ok(None)
        }
    }) {
        Ok(text) => AtBase {
            text,
            said: BaseSaid::default(),
        },
        Err(e) => unread(reason(&e)),
    }
}

/// The text of the file `rel` of the checkout `dir` in `commit`: none when the commit has no such
/// file; the error of git, or why the entry is not read, else. Git lists the path of the commit,
/// as it is and never as a pattern, and reads its blob: no message of git, which git translates,
/// tells the cases apart (WORK-17).
pub(crate) fn file_at(dir: &Path, commit: &str, rel: &str) -> Result<Option<String>, String> {
    file_in(dir, commit, rel, &[])
}

/// As `file_at`, with `env` for git, as its language: for the tests of the language of git. A file
/// of a submodule is read in the submodule, at the commit that `commit` records for it; a commit
/// that records no submodule there has no such file (FILES-112, FILES-113).
pub(crate) fn file_in(
    dir: &Path,
    commit: &str,
    rel: &str,
    env: &[(&str, &OsStr)],
) -> Result<Option<String>, String> {
    if commit.starts_with('-') {
        return Err(format!("{commit} is no commit"));
    }
    // A path whose last segment is empty, `.` or `..` names a folder: no file. Git would list the
    // children of the folder, and one of them would stand for it.
    if matches!(rel.rsplit('/').next().unwrap_or_default(), "" | "." | "..") {
        return Ok(None);
    }
    if let Some((outer, rest)) = tree_git_submodule::holder(dir, rel) {
        match entry(dir, commit, &outer, env)? {
            Some(e) if e.mode == GITLINK => return file_in(&dir.join(&outer), &e.id, &rest, env),
            // A folder at the base: its files are in the commit itself.
            Some(e) if e.kind == "tree" => {}
            _ => return Ok(None),
        }
    }
    let Some(e) = entry(dir, commit, rel, env)? else {
        return Ok(None);
    };
    // Only a plain or an executable blob is a file; a link is not read, as its text would be its
    // target; a folder or a submodule is no file.
    if e.mode == "120000" {
        return Err("a link at the base".into());
    }
    if e.kind != "blob" || !matches!(e.mode.as_str(), "100644" | "100755") {
        return Ok(None);
    }
    let bytes = sync::with_env(dir, &["cat-file", "blob", &e.id], None, env, LIMIT)?;
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}

/// The entry of the path `rel` in `commit` of the checkout `dir`: its mode, its kind and its id;
/// none when the commit has no such path. Git lists the path as it is, never as a pattern, and
/// reads its blob: no message of git, which git translates, tells the cases apart (WORK-17).
fn entry(
    dir: &Path,
    commit: &str,
    rel: &str,
    env: &[(&str, &OsStr)],
) -> Result<Option<Entry>, String> {
    let listed = sync::with_env(
        dir,
        &["--literal-pathspecs", "ls-tree", "-z", commit, "--", rel],
        None,
        env,
        LIMIT,
    )?;
    let listed = String::from_utf8_lossy(&listed);
    // `<mode> <type> <id>\t<path>`: the one entry that git matched; a folder named so is one tree
    // entry. A file path matches one entry: more is a tree that lists a path twice, which is not
    // read.
    let entries: Vec<&str> = listed.split('\0').filter(|e| !e.is_empty()).collect();
    let meta = match entries[..] {
        [] => return Ok(None),
        [one] => one.split_once('\t').map_or("", |(meta, _)| meta),
        _ => return Err(format!("git listed {} entries for {rel}", entries.len())),
    };
    let mut parts = meta.split(' ').map(str::to_string);
    Ok(Some(Entry {
        mode: parts.next().unwrap_or_default(),
        kind: parts.next().unwrap_or_default(),
        id: parts.next().unwrap_or_default(),
    }))
}

/// An entry of a tree of git: `100644 blob <id>`, `040000 tree <id>`, `160000 commit <id>`.
struct Entry {
    mode: String,
    kind: String,
    id: String,
}

/// The last line of an error of git, without `fatal: `, at most 60 chars.
fn reason(error: &str) -> String {
    let line = error
        .lines()
        .rev()
        .find(|l| !l.trim().is_empty())
        .unwrap_or(error)
        .trim();
    line.strip_prefix("fatal: ")
        .unwrap_or(line)
        .chars()
        .take(60)
        .collect()
}
