//! The base of the worktree changed view that the user chooses (FILES-91 to FILES-97): the local
//! branches to choose from, whether a name names a commit, and the fetch of a branch that only
//! `origin` has. Git runs away from the UI loop: the runtime does an `Ask` and gives its `Answer`.
use super::Tree;
use crate::setup::sync::git;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Git that reads gets this long.
const LIMIT: Duration = Duration::from_secs(5);
/// A fetch goes over the network: it gets longer.
const FETCH: Duration = Duration::from_secs(60);

/// What a name that the user typed names (FILES-93, FILES-94, FILES-99).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// A ref with a commit, by its full name: a local branch, a ref of a remote such as
    /// `origin/main`, or a tag, in this order.
    Commit(String),
    /// A valid branch name that names no ref here: `origin` may have it.
    Missing,
    /// No valid branch name: an option of git, a rev expression, a commit id (FILES-99).
    Invalid,
    /// Git could not check the name: its error (FILES-95).
    Error(String),
}

/// The kinds of refs that a typed name can name, in the order in which they count (FILES-93).
const KINDS: [&str; 3] = ["refs/heads/", "refs/remotes/", "refs/tags/"];

/// The name of a ref without its kind, as the user typed it: `refs/heads/topic` is `topic`.
pub fn short(name: &str) -> &str {
    KINDS.iter().find_map(|kind| name.strip_prefix(kind)).unwrap_or(name)
}

/// The commit of a base of the delta whose text the delta reads (WORK-6, WORK-14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rev {
    /// The last commit of a branch, as `main` or `origin/main`.
    Branch(String),
    /// The merge base of `HEAD` and the base of the worktree changed view: the chosen one, or none
    /// for the default (FILES-97).
    MergeBase(Option<String>),
}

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
    match super::worktree::split(rel) {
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
    let at = |commit: &str, name: &str| match file_at(dir, commit, rel, &[]) {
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
            let name = to.clone().unwrap_or_else(|| super::worktree::default_base(dir).to_string());
            match super::worktree::base(dir, Some(&name)) {
                Ok(commit) => at(&commit, &name),
                // WORK-17: git HEAD in place of the base; a HEAD with no commit yet has no file.
                Err(e) => {
                    let missing = Some(reason(&e));
                    // A folder in no repository has no commit at HEAD, as a repository with none yet.
                    let head = match crate::repo::root(dir) {
                        Some(_) => asks(dir, &["rev-parse", "--verify", "-q", "HEAD^{commit}"]),
                        None => Ok(false),
                    };
                    match head {
                        Ok(true) => {
                            let head = at("HEAD", &name);
                            AtBase { text: head.text, said: BaseSaid { missing, ..head.said } }
                        }
                        Ok(false) => AtBase { text: None, said: said(&name, missing) },
                        Err(e) => AtBase { text: None, said: BaseSaid { missing, unread: Some(reason(&e)), ..said(&name, None) } },
                    }
                }
            }
        }
    }
}

/// The text of the file `rel` of the checkout `dir` in `commit`: none when the commit has no such
/// file; the error of git else. Git lists the path of the commit and reads its blob: no message of
/// git, which git translates, tells the cases apart (WORK-17). `env`: for git, as its language.
pub(crate) fn file_at(dir: &Path, commit: &str, rel: &str, env: &[(&str, &std::ffi::OsStr)]) -> Result<Option<String>, String> {
    if commit.starts_with('-') {
        return Err(format!("{commit} is no commit"));
    }
    let listed = crate::setup::sync::with_env(dir, &["ls-tree", "-z", commit, "--", rel], None, env, LIMIT)?;
    let listed = String::from_utf8_lossy(&listed);
    // `<mode> <type> <id>\t<path>`: only a blob is a file.
    let entry = listed.split('\0').next().and_then(|e| e.split('\t').next()).unwrap_or_default();
    let mut parts = entry.split(' ');
    let (kind, id) = (parts.nth(1), parts.next());
    let Some(id) = id.filter(|_| kind == Some("blob")) else { return Ok(None) };
    let bytes = crate::setup::sync::with_env(dir, &["cat-file", "blob", id], None, env, LIMIT)?;
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}

/// The last line of an error of git, without `fatal: `, at most 60 chars.
fn reason(error: &str) -> String {
    let line = error.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or(error).trim();
    line.strip_prefix("fatal: ").unwrap_or(line).chars().take(60).collect()
}

/// The work of git for the base window, in the checkout `dir` of the repository `root`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    Branches { root: PathBuf, dir: PathBuf },
    Check { root: PathBuf, dir: PathBuf, name: String },
    Fetch { root: PathBuf, dir: PathBuf, name: String },
}

/// What git told for an `Ask`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Branches { dir: PathBuf, list: Result<Vec<String>, String> },
    Checked { dir: PathBuf, name: String, found: Found },
    Fetched { dir: PathBuf, name: String, result: Result<(), String> },
}

impl Ask {
    /// The answer of an ask that failed with `error` before git told anything: the failure of its
    /// own kind, so that it takes the place of no other ask.
    pub fn failed(self, error: String) -> Answer {
        match self {
            Ask::Branches { dir, .. } => Answer::Branches { dir, list: Err(error) },
            Ask::Check { dir, name, .. } => Answer::Checked { dir, name, found: Found::Error(error) },
            Ask::Fetch { dir, name, .. } => Answer::Fetched { dir, name, result: Err(error) },
        }
    }
}

/// Does an ask: it runs git, so it runs away from the UI loop.
pub fn perform(ask: Ask) -> Answer {
    match ask {
        Ask::Branches { root, dir } => Answer::Branches { list: branches(&root.join(&dir)), dir },
        Ask::Check { root, dir, name } => Answer::Checked { found: check(&root.join(&dir), &name), dir, name },
        // The worktrees share the branches of the main checkout; git there takes a relative URL of
        // `origin` from the folder that it names.
        Ask::Fetch { root, dir, name } => Answer::Fetched { result: fetch(&root, &name), dir, name },
    }
}

/// The local branches of the repository of `dir`, in the order of their names (FILES-91).
pub fn branches(dir: &Path) -> Result<Vec<String>, String> {
    let out = git(dir, &["for-each-ref", "--format=%(refname:short)", "refs/heads"], LIMIT)?;
    Ok(out.lines().filter(|l| !l.is_empty()).map(str::to_string).collect())
}

/// A valid name of a branch, as git checks the name of a ref, with no expansion such as `@{-1}`:
/// none that git takes for an option, `HEAD`, or a full commit id (FILES-99).
/// The error of git when git itself fails (FILES-95).
fn valid(dir: &Path, name: &str) -> Result<bool, String> {
    let id = name.len() == 40 && name.chars().all(|c| c.is_ascii_hexdigit());
    let ruled_out = name.is_empty() || name.starts_with('-') || name == "HEAD" || id;
    if ruled_out {
        return Ok(false);
    }
    asks(dir, &["check-ref-format", &format!("refs/heads/{name}")])
}

/// A question to git that it answers with its exit code: yes, no (exit code 1 and no message), or
/// the error of git when it fails otherwise, as when it is not a repository or takes too long.
fn asks(dir: &Path, args: &[&str]) -> Result<bool, String> {
    match git(dir, args, LIMIT) {
        Ok(_) => Ok(true),
        Err(e) if e.ends_with("ended with exit status: 1") => Ok(false),
        Err(e) => Err(e),
    }
}

/// The message for a name that is no branch (FILES-99).
pub fn no_branch(name: &str) -> String {
    format!("{name} is not a branch")
}

/// What `name` names in the repository of `dir`: only a ref counts, no rev expression (FILES-93,
/// FILES-94, FILES-99).
pub fn check(dir: &Path, name: &str) -> Found {
    match valid(dir, name) {
        Err(e) => return Found::Error(e),
        Ok(false) => return Found::Invalid,
        Ok(true) => {}
    }
    for kind in KINDS {
        let full = format!("{kind}{name}");
        match asks(dir, &["rev-parse", "--verify", "-q", &format!("{full}^{{commit}}")]) {
            Ok(true) => return Found::Commit(full),
            Ok(false) => {}
            Err(e) => return Found::Error(e),
        }
    }
    Found::Missing
}

/// Fetch the branch `name` of `origin` into the local branch of the same name (FILES-94); the
/// error of git when it fails (FILES-95). No file of the checkout, no other ref, no tag and no
/// `FETCH_HEAD` changes (FILES-98).
pub fn fetch(dir: &Path, name: &str) -> Result<(), String> {
    if !valid(dir, name)? {
        return Err(no_branch(name));
    }
    let spec = format!("refs/heads/{name}:refs/heads/{name}");
    git(dir, &["fetch", "-q", "--no-tags", "--no-recurse-submodules", "--no-write-fetch-head", "--refmap=", "origin", &spec], FETCH).map(drop)
}

impl Tree {
    /// The base that the user chose for the checkout `dir`, from the repo root (FILES-93).
    pub fn base_of(&self, dir: &Path) -> Option<&str> {
        self.git.bases.get(dir).map(String::as_str)
    }

    /// The user chose the base `name` for the checkout `dir`: none when it was the base already,
    /// else whether the view shows that checkout. Then the view lists its changes again from no
    /// rows, and the caller asks for the scan (FILES-93).
    pub fn set_base(&mut self, dir: PathBuf, name: String) -> Option<bool> {
        let shows = self.changes_dir().as_ref() == Some(&dir);
        if self.base_of(&dir) == Some(name.as_str()) {
            return None;
        }
        self.git.bases.insert(dir, name);
        if !shows {
            return Some(false);
        }
        self.files.clear();
        self.deleted.clear();
        self.drop_changes();
        self.pending = None;
        self.scanned = None;
        Some(true)
    }

    /// The name of the base of the checkout `dir`: the chosen one, else the one that git counted
    /// from last for it (FILES-96, FILES-97).
    pub fn base_name(&self, dir: &Path) -> Option<&str> {
        self.base_of(dir).or_else(|| self.git.known.get(dir).map(String::as_str)).map(short)
    }

    /// The base that the head of the tree names (FILES-96).
    pub fn shown_base(&self) -> Option<&str> {
        self.changes_dir().and_then(|dir| self.base_name(&dir))
    }
}

#[cfg(test)]
#[path = "base_tests.rs"]
mod tests;
