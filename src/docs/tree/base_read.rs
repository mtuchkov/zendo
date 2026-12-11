//! The texts of the bases of the delta: at a branch, at the merge base of the worktree, or at git
//! HEAD, with what the base was or why it was not read (WORK-6, WORK-14 to WORK-17).
use super::{Found, LIMIT, Rev, asks, check, short};
use std::path::Path;

/// What the delta learned about its base with a text (WORK-15, WORK-17).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BaseSaid {
    /// The name of the base, as the user knows it: `main`, `origin/main`, `topic`.
    pub base: Option<String>,
    /// Why the base of the worktree is missing: the text is that of git HEAD then (WORK-17).
    pub missing: Option<String>,
    /// Why the base was not read: no text is no new file then (WORK-15, WORK-17).
    pub unread: Option<String>,
}

/// The text of a file at a base of the delta, and what the base was.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AtBase {
    /// The text; none when the commit has no such file.
    pub text: Option<String>,
    pub said: BaseSaid,
}

/// The text of the file `rel`, from the root, at `rev` in its checkout (WORK-6, WORK-14).
pub fn at_base(root: &Path, rel: &str, rev: &Rev) -> AtBase {
    match crate::docs::tree::worktree::split(rel) {
        Some((wt, rest)) => read_at(&root.join(wt), rest, rev),
        None => read_at(root, rel, rev),
    }
}

/// The text of the file `rel` of the checkout `dir` at `rev`. A branch that is not there is not
/// read, with why; only a commit that is there without the file gives no text, a new file. With no
/// merge base to find, the text of git HEAD, and why (WORK-15, WORK-17).
pub fn read_at(dir: &Path, rel: &str, rev: &Rev) -> AtBase {
    let said = |name: &str, missing: Option<String>| BaseSaid { base: Some(short(name).to_string()), missing, unread: None };
    // A commit that is there: its file, none for a new file, or why git could not read it.
    let at = |commit: &str, name: &str| match file_at(dir, commit, rel) {
        Ok(text) => AtBase { text, said: said(name, None) },
        Err(e) => AtBase { text: None, said: BaseSaid { unread: Some(reason(&e)), ..said(name, None) } },
    };
    let unread = |name: &str, why: String| AtBase { text: None, said: BaseSaid { unread: Some(why), ..said(name, None) } };
    match rev {
        Rev::Branch(name) => match check(dir, name) {
            Found::Commit(full) => at(&full, name),
            Found::Error(e) => unread(name, reason(&e)),
            Found::Missing | Found::Invalid => unread(name, format!("no branch {name}")),
        },
        Rev::MergeBase(to) => {
            let name = to.clone().unwrap_or_else(|| crate::docs::tree::worktree::default_base(dir).to_string());
            match crate::docs::tree::worktree::base(dir, Some(&name)) {
                Ok(commit) => at(&commit, &name),
                // WORK-17: git HEAD in place of the base.
                Err(e) => {
                    let head = read_head(dir, rel);
                    AtBase { text: head.text, said: BaseSaid { unread: head.said.unread, ..said(&name, Some(reason(&e))) } }
                }
            }
        }
    }
}

/// The text of the file `rel`, from the root, at git HEAD of its checkout (WORK-15, WORK-17).
pub fn at_head(root: &Path, rel: &str) -> AtBase {
    match crate::docs::tree::worktree::split(rel) {
        Some((wt, rest)) => read_head(&root.join(wt), rest),
        None => read_head(root, rel),
    }
}

/// The text of the file `rel` of the checkout `dir` at git HEAD: none for a new file, when HEAD has
/// no such path or no commit yet, or the folder is in no repository; else not read, with why, as
/// for a folder that is not there or a broken object (WORK-15, WORK-17).
pub fn read_head(dir: &Path, rel: &str) -> AtBase {
    let unread = |why: String| AtBase { text: None, said: BaseSaid { unread: Some(why), ..BaseSaid::default() } };
    if !dir.is_dir() {
        return unread(reason("the folder of the checkout is not there"));
    }
    let head = match crate::repo::root(dir) {
        Some(_) => asks(dir, &["rev-parse", "--verify", "-q", "HEAD^{commit}"]),
        None => Ok(false),
    };
    match head.and_then(|commit| if commit { file_at(dir, "HEAD", rel) } else { Ok(None) }) {
        Ok(text) => AtBase { text, said: BaseSaid::default() },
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

/// As `file_at`, with `env` for git, as its language: for the tests of the language of git.
pub(super) fn file_in(dir: &Path, commit: &str, rel: &str, env: &[(&str, &std::ffi::OsStr)]) -> Result<Option<String>, String> {
    if commit.starts_with('-') {
        return Err(format!("{commit} is no commit"));
    }
    // A path whose last segment is empty, `.` or `..` names a folder: no file. Git would list the
    // children of the folder, and one of them would stand for it.
    if matches!(rel.rsplit('/').next().unwrap_or_default(), "" | "." | "..") {
        return Ok(None);
    }
    let listed = crate::setup::sync::with_env(dir, &["--literal-pathspecs", "ls-tree", "-z", commit, "--", rel], None, env, LIMIT)?;
    let listed = String::from_utf8_lossy(&listed);
    // `<mode> <type> <id>\t<path>`: the one entry that git matched, when it is a plain or
    // executable blob, is the file; a folder named so is one tree entry. A file path matches one
    // entry: more is a tree that lists a path twice, which is not read.
    let entries: Vec<&str> = listed.split('\0').filter(|e| !e.is_empty()).collect();
    let entry = match entries[..] {
        [] => "",
        [one] => one.split_once('\t').map_or("", |(meta, _)| meta),
        _ => return Err(format!("git listed {} entries for {rel}", entries.len())),
    };
    // Only a plain or an executable blob is a file; a link is not read, as its text would be its
    // target; a folder or a submodule is no file.
    let mut parts = entry.split(' ');
    let (mode, kind, id) = (parts.next(), parts.next(), parts.next());
    if mode == Some("120000") {
        return Err("a link at the base".into());
    }
    let file = kind == Some("blob") && matches!(mode, Some("100644" | "100755"));
    let Some(id) = id.filter(|_| file) else { return Ok(None) };
    let bytes = crate::setup::sync::with_env(dir, &["cat-file", "blob", id], None, env, LIMIT)?;
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}

/// The last line of an error of git, without `fatal: `, at most 60 chars.
fn reason(error: &str) -> String {
    let line = error.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or(error).trim();
    line.strip_prefix("fatal: ").unwrap_or(line).chars().take(60).collect()
}
