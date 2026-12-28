//! Git for the file tree, away from the UI loop (CORE-1): the files of a checkout that differ from
//! the merge base of its branch and a base (FILES-27, FILES-93), their diff for the recap
//! (FILES-28), and the scans of the tree with them. The source of the tree of the platform gets
//! the scans through `KNOWS`, which the root gives it (PILLAR-18).
use super::tree_git_submodule::{self as submodule, Link};
use crate::atomic;
use crate::core::shared::tree::worktree::{Change, ChangeKind};
use crate::core::shared::tree::{Made, Scan, Scanned, Want};
use crate::docs::tree::{named_of, notes_of};
use crate::runtime::platform::tree_walk::{Walk, Walked};
use crate::setup::sync::git;
use crate::text::git_ref;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, mem};

/// Git in a worktree gets this long.
const LIMIT: Duration = Duration::from_secs(5);
/// Paths as they are, not quoted.
const PLAIN: [&str; 2] = ["-c", "core.quotepath=off"];

/// Does a scan, with what the view makes of its files.
pub fn perform(scan: Scan) -> Scanned {
    answer(scan).with_made()
}

/// Does a scan, without what the view makes of its files: what a source compares with its last
/// answer.
pub fn answer(scan: Scan) -> Scanned {
    answer_walked(scan, false).0
}

/// Does a scan with the walk and what it found: the folders that a watch follows (FILES-102),
/// and, for the changed view, the changes of its checkout and the base that they count from
/// (FILES-96). The changed view walks its worktree only when `folders` asks for them.
pub fn answer_walked(scan: Scan, folders: bool) -> (Scanned, Option<(Walk, Walked)>) {
    let changed = matches!(scan.want, Want::Changes { .. });
    let walk = Walk::of(&scan).filter(|_| folders || !changed);
    let walked = walk.as_ref().map(Walk::all);
    let (files, dirs) = match (&walk, &walked) {
        (Some(walk), Some(walked)) if !changed => (walked.files.clone(), walk.dirs(walked)),
        _ => (Vec::new(), Vec::new()),
    };
    let mut found = Scanned {
        notes_files: notes_of(&scan),
        named_files: named_of(&scan),
        files,
        dirs,
        changes: None,
        made: Made::default(),
        against: None,
        main_from_origin: false,
        scan,
    };
    if let Want::Changes { worktree, base } = &found.scan.want {
        let dir = found.scan.root.join(worktree);
        let named = base_name(&dir, base.as_deref());
        found.main_from_origin = named == Err(Unbased::MainFromOrigin);
        found.against = Some(shown(&named));
        let named = named.map_err(Unbased::text);
        found.changes = Some(named.and_then(|to| changes(&dir, Some(&to))));
    }
    (found, walk.zip(walked))
}

/// A default base: the name that the user knows, and its full ref (FILES-97, FILES-81).
const MAIN: [&str; 2] = ["main", "refs/heads/main"];
const ORIGIN: [&str; 2] = ["origin/main", "refs/remotes/origin/main"];
/// Why a checkout has no default base, and what the user can do (FILES-128).
const NEITHER: &str = "no main and no origin/main: create main or choose a base in the tree head";
/// A worktree with no local `main` while `origin/main` is there: the core makes `main` from it
/// (FILES-147); the words stay while git refuses (FILES-148).
const NO_LOCAL: &str = "no local main, only origin/main";

/// The default base of a checkout, as the refs of its repository have it (FILES-97).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefaultBase {
    /// A branch that is there, by its full ref, so that no branch or tag of the same short name
    /// stands for it: `main` for a worktree; `origin/main`, else `main`, for the main checkout
    /// (FILES-81).
    Is(&'static str),
    /// A worktree whose repository has `origin/main` and no local `main` (FILES-147).
    MainFromOrigin,
    /// Neither `main` nor `origin/main` (FILES-128).
    Neither,
}

/// Why a checkout has no base to count from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unbased {
    /// The local `main` of a worktree can come from `origin/main` (FILES-147).
    MainFromOrigin,
    /// Neither `main` nor `origin/main` (FILES-128).
    Neither,
    /// The error of git, as in a folder of no repository.
    Git(String),
}

impl Unbased {
    /// The words for the user: what is missing, or the error of git.
    pub(crate) fn text(self) -> String {
        match self {
            Unbased::MainFromOrigin => NO_LOCAL.to_string(),
            Unbased::Neither => NEITHER.to_string(),
            Unbased::Git(e) => e,
        }
    }
}

/// The branch that the changes of `dir` count from while the user chose none (FILES-97): only the
/// local `main` for a worktree, never `origin/main`; `origin/main` for the main checkout, so that
/// the commits that origin does not have count too, else `main` (FILES-81). The error of git when
/// git could not tell, as in a folder of no repository.
pub fn default_base(dir: &Path) -> Result<DefaultBase, String> {
    // A pattern of `for-each-ref` takes the refs below it too: only a whole line is the ref.
    let refs = git(
        dir,
        &["for-each-ref", "--format=%(refname)", MAIN[1], ORIGIN[1]],
        LIMIT,
    )?;
    let has = |[_, full]: [&str; 2]| refs.lines().any(|l| l == full);
    let main_checkout = main_checkout(dir)?;
    Ok(match (has(MAIN), has(ORIGIN)) {
        (_, true) if main_checkout => DefaultBase::Is(ORIGIN[1]),
        (true, _) => DefaultBase::Is(MAIN[1]),
        (false, true) => DefaultBase::MainFromOrigin,
        (false, false) => DefaultBase::Neither,
    })
}

/// Whether `dir` is the main checkout of its repository, not a linked worktree: its git folder is
/// the common one, also when `.git` is a file, as with `--separate-git-dir` (FILES-81).
fn main_checkout(dir: &Path) -> Result<bool, String> {
    let dirs = git(
        dir,
        &[
            "rev-parse",
            "--path-format=absolute",
            "--git-dir",
            "--git-common-dir",
        ],
        LIMIT,
    )?;
    let lines: Vec<&str> = dirs.lines().collect();
    Ok(matches!(lines[..], [git_dir, common] if git_dir == common))
}

/// The name of the base of `dir`, for git: the chosen one `to` (FILES-100), else the full ref of the
/// default one (FILES-97); or why there is none (FILES-128, FILES-147). The view shows it short.
pub(crate) fn base_name(dir: &Path, to: Option<&str>) -> Result<String, Unbased> {
    if let Some(to) = to {
        return Ok(to.to_string());
    }
    match default_base(dir).map_err(Unbased::Git)? {
        DefaultBase::Is(name) => Ok(name.to_string()),
        DefaultBase::MainFromOrigin => Err(Unbased::MainFromOrigin),
        DefaultBase::Neither => Err(Unbased::Neither),
    }
}

/// The name of the base, as the head of the tree and the delta show it: the one of `base_name`, else
/// `main` (FILES-96, FILES-128).
pub(crate) fn shown<E>(named: &Result<String, E>) -> String {
    named
        .as_ref()
        .map_or_else(|_| MAIN[0].to_string(), String::clone)
}

/// The commit of the base `to` (none: `default_base`) that the branch started from, or the last one
/// merged into it (FILES-93). Git says nothing when they have no commit in common.
pub(crate) fn base(wt: &Path, to: Option<&str>) -> Result<String, String> {
    let to = base_name(wt, to).map_err(Unbased::text)?;
    // A name that starts with `-` would be an option of git.
    if to.starts_with('-') {
        return Err(format!("{to} is no branch"));
    }
    let none = || {
        format!(
            "the branch has no commit in common with {}",
            git_ref::short(&to)
        )
    };
    match git(wt, &["merge-base", "HEAD", &to], LIMIT) {
        Ok(b) if !b.is_empty() => Ok(b),
        Err(e) if !e.is_empty() => Err(e),
        _ => Err(none()),
    }
}

/// The files that git does not track and does not ignore, from the worktree, without the backups
/// `name~~` of zendo (WRITE-24).
fn untracked(wt: &Path) -> Result<Vec<String>, String> {
    // `-z`: each path as it is, also with a tab, a quote or a new line in it.
    let out = git(
        wt,
        &[
            PLAIN[0],
            PLAIN[1],
            "ls-files",
            "-z",
            "--others",
            "--exclude-standard",
        ],
        LIMIT,
    )?;
    Ok(out
        .split('\0')
        .filter(|l| !l.is_empty() && !atomic::is_backup(Path::new(l)))
        .map(str::to_string)
        .collect())
}

/// The changes of `git diff --raw -z`: `:<old mode> <new mode> <old id> <new id> <status>`, then
/// one path, or two for a move; a move gives its two places (FILES-87). A changed or new submodule
/// gives its link too (FILES-111).
fn parse(out: &str) -> (Vec<Change>, Vec<Link>) {
    let mut parts = out.split('\0').filter(|p| !p.is_empty());
    let change = |rel: &str, kind| Change {
        rel: rel.into(),
        kind,
    };
    let (mut found, mut links) = (Vec::new(), Vec::new());
    while let (Some(meta), Some(path)) = (parts.next(), parts.next()) {
        let fields: Vec<&str> = meta.trim_start_matches(':').split(' ').collect();
        let (status, link) = match fields[..] {
            [old, new, id, _, status] => (status, Link::of(old, new, id, path)),
            _ => (meta, None),
        };
        links.extend(link);
        found.extend(match status.chars().next() {
            Some('R') => parts.next().map_or_else(Vec::new, |to| {
                vec![
                    change(path, ChangeKind::MovedTo(to.into())),
                    change(to, ChangeKind::MovedFrom(path.into())),
                ]
            }),
            // A copy has two paths too: the copy is a new file, its source stays.
            Some('C') => parts
                .next()
                .map_or_else(Vec::new, |to| vec![change(to, ChangeKind::Added)]),
            Some('D') => vec![change(path, ChangeKind::Deleted)],
            Some('A') => vec![change(path, ChangeKind::Added)],
            _ => vec![change(path, ChangeKind::Modified)],
        });
    }
    (found, links)
}

/// A new file at the old place of a move is a new file: the move is a deleted and a new file then.
fn with_new(mut out: Vec<Change>, new: Vec<String>) -> Vec<Change> {
    for rel in new.into_iter().map(PathBuf::from) {
        match out.iter().position(|c| c.rel == rel) {
            Some(i) => {
                if let ChangeKind::MovedTo(to) = mem::replace(&mut out[i].kind, ChangeKind::Added) {
                    out.iter_mut()
                        .filter(|c| c.rel == to)
                        .for_each(|c| c.kind = ChangeKind::Added);
                }
            }
            None => out.push(Change {
                rel,
                kind: ChangeKind::Added,
            }),
        }
    }
    out
}

/// The pathspec of git that leaves out the backups `name~~` of zendo, also committed ones, so that
/// git pairs none in a rename and shows no hunk of one (WRITE-24, S73-2).
const NO_BACKUPS: &str = ":(exclude,glob)**/*~~";

/// The files that differ from the base: changed, new (also not tracked), deleted and moved, in path
/// order, without the backups `name~~` of zendo (WRITE-24); the files of a changed submodule in
/// place of its row (FILES-111); or the error of git. `to`: the base that the user chose
/// (FILES-93), none for `default_base`.
pub fn changes(wt: &Path, to: Option<&str>) -> Result<Vec<Change>, String> {
    let mut out = changes_at(wt, Some(&base(wt, to)?))?;
    out.retain(|c| !atomic::is_backup(&c.rel));
    out.sort_by(|a, b| a.rel.cmp(&b.rel));
    out.dedup_by(|a, b| a.rel == b.rel);
    Ok(out)
}

/// The changes of the checkout `dir` against the commit `base`; with none, against no file: each
/// file is new then (FILES-114). A changed submodule gives the changes of its files against the
/// commit that `base` records for it (FILES-111, FILES-113).
pub(in crate::runtime) fn changes_at(
    dir: &Path,
    base: Option<&str>,
) -> Result<Vec<Change>, String> {
    let base = match base {
        Some(b) => b.to_string(),
        None => submodule::empty_tree(dir)?,
    };
    // `--ignore-submodules=none`: a submodule with changes that are not committed, or with files
    // that git does not track, is a change too.
    let args = [
        PLAIN[0],
        PLAIN[1],
        "diff",
        "--raw",
        "-z",
        "-M",
        "--no-abbrev",
        "--ignore-submodules=none",
        &base,
        "--",
        ".",
        NO_BACKUPS,
    ];
    let (found, links) = parse(&git(dir, &args, LIMIT)?);
    Ok(with_new(
        submodule::expand(dir, found, links),
        untracked(dir)?,
    ))
}

/// The diff of the worktree against the base `to` (none: `default_base`), with the text of each new
/// file, up to `max` chars (FILES-93).
pub fn diff(wt: &Path, max: usize, to: Option<&str>) -> String {
    let Ok(base) = base(wt, to) else {
        return String::new();
    };
    // FILES-116: the changes of the files of a submodule against its recorded commit.
    let args = [
        PLAIN[0],
        PLAIN[1],
        "diff",
        "--no-renames",
        "--submodule=diff",
        &base,
        "--",
        ".",
        NO_BACKUPS,
    ];
    let mut out = git(wt, &args, LIMIT).unwrap_or_default();
    for f in untracked(wt).unwrap_or_default() {
        let text = fs::read_to_string(wt.join(&f)).unwrap_or_default();
        out.push_str(&format!("\n--- new file {f}\n{text}"));
        if out.len() >= max {
            break;
        }
    }
    out.chars().take(max).collect()
}

#[cfg(test)]
#[path = "tree_git_tests.rs"]
mod tests;
