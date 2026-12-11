//! The worktree of an agent session, `.worktrees/<id>` (SESSIONS-21): its files (FILES-26), and the
//! files that differ from the merge base of its branch and `main` (FILES-27).
use super::*;
use crate::setup::sync::git;
use super::submodule::Link;

/// Git in a worktree gets this long.
const LIMIT: Duration = Duration::from_secs(5);
/// Paths as they are, not quoted.
const PLAIN: [&str; 2] = ["-c", "core.quotepath=off"];

/// The folder of the worktree of agent session `n`, from the repo root: the id of the session is the
/// number of its worktree (SESSIONS-23).
pub fn rel(n: usize) -> PathBuf {
    Path::new(".worktrees").join(n.to_string())
}

/// The worktree of agent session `n`, when git made it: it is a repository (ZENDO-8). Agent session 0 works
/// in the main checkout and has none (SESSIONS-23).
pub fn of(root: &Path, n: usize) -> Option<PathBuf> {
    if n == 0 {
        return None;
    }
    let rel = rel(n);
    crate::repo::is_repo(&root.join(&rel)).then_some(rel)
}

/// `.worktrees/3/src/main.rs` → (`.worktrees/3`, `src/main.rs`); `None` outside a worktree.
pub fn split(rel: &str) -> Option<(&str, &str)> {
    let id = rel.strip_prefix(".worktrees/")?.split('/').next()?;
    let end = ".worktrees/".len() + id.len();
    Some((&rel[..end], rel.get(end + 1..).filter(|r| !r.is_empty())?))
}

/// `.worktrees/3/src/main.rs` → `src/main.rs`, for the top line (FILES-34); any other path as it is.
pub fn in_worktree(rel: &str) -> String {
    split(rel).map_or_else(|| rel.to_string(), |(_, rest)| rest.to_string())
}

/// The branch that the changes of `dir` count from while the user chose none (FILES-97): `main` for
/// a worktree; `origin/main` for the main checkout, where it is there, so that the commits that
/// origin does not have count too (FILES-81).
pub fn default_base(dir: &Path) -> &'static str {
    let main_checkout = dir.join(".git").is_dir();
    let origin = || git(dir, &["rev-parse", "--verify", "-q", "refs/remotes/origin/main"], LIMIT).is_ok_and(|s| !s.is_empty());
    if main_checkout && origin() { "origin/main" } else { "main" }
}

/// The commit of the base `to` (none: `default_base`) that the branch started from, or the last one
/// merged into it (FILES-93). Git says nothing when they have no commit in common.
pub(crate) fn base(wt: &Path, to: Option<&str>) -> Result<String, String> {
    let to = to.unwrap_or_else(|| default_base(wt));
    // A name that starts with `-` would be an option of git.
    if to.starts_with('-') {
        return Err(format!("{to} is no branch"));
    }
    let none = || format!("the branch has no commit in common with {to}");
    match git(wt, &["merge-base", "HEAD", to], LIMIT) {
        Ok(b) if !b.is_empty() => Ok(b),
        Err(e) if !e.is_empty() => Err(e),
        _ => Err(none()),
    }
}

/// The files that git does not track and does not ignore, from the worktree, without the backups
/// `name~~` of zendo (WRITE-24).
fn untracked(wt: &Path) -> Result<Vec<String>, String> {
    // `-z`: each path as it is, also with a tab, a quote or a new line in it.
    let out = git(wt, &[PLAIN[0], PLAIN[1], "ls-files", "-z", "--others", "--exclude-standard"], LIMIT)?;
    Ok(out.split('\0').filter(|l| !l.is_empty() && !crate::atomic::is_backup(Path::new(l))).map(str::to_string).collect())
}

/// The kind of the change of a file (FILES-83). A moved or renamed file has two places: the old
/// one names the new one, and the new one the old one (FILES-84, FILES-85).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Modified,
    Deleted,
    /// The old place of a move, with its new place.
    MovedTo(PathBuf),
    /// The new place of a move, with its old place.
    MovedFrom(PathBuf),
}

impl ChangeKind {
    /// The letter of `git status` (FILES-83).
    pub fn letter(&self) -> char {
        match self {
            ChangeKind::Added => 'A',
            ChangeKind::Modified => 'M',
            ChangeKind::Deleted => 'D',
            ChangeKind::MovedTo(_) | ChangeKind::MovedFrom(_) => 'R',
        }
    }
}

/// A file that differs from the base, from the worktree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub rel: PathBuf,
    pub kind: ChangeKind,
}

impl Change {
    /// The change with its paths in the folder `outer`: a file of a submodule (FILES-111).
    pub(super) fn under(self, outer: &Path) -> Change {
        let kind = match self.kind {
            ChangeKind::MovedTo(to) => ChangeKind::MovedTo(outer.join(to)),
            ChangeKind::MovedFrom(from) => ChangeKind::MovedFrom(outer.join(from)),
            kind => kind,
        };
        Change { rel: outer.join(self.rel), kind }
    }
}

/// The changes of `git diff --raw -z`: `:<old mode> <new mode> <old id> <new id> <status>`, then
/// one path, or two for a move; a move gives its two places (FILES-87). A changed or new submodule
/// gives its link too (FILES-111).
fn parse(out: &str) -> (Vec<Change>, Vec<Link>) {
    let mut parts = out.split('\0').filter(|p| !p.is_empty());
    let change = |rel: &str, kind| Change { rel: rel.into(), kind };
    let (mut found, mut links) = (Vec::new(), Vec::new());
    while let (Some(meta), Some(path)) = (parts.next(), parts.next()) {
        let fields: Vec<&str> = meta.trim_start_matches(':').split(' ').collect();
        let (status, link) = match fields[..] {
            [old, new, id, _, status] => (status, Link::of(old, new, id, path)),
            _ => (meta, None),
        };
        links.extend(link);
        found.extend(match status.chars().next() {
            Some('R') => parts.next().map_or_else(Vec::new, |to| vec![change(path, ChangeKind::MovedTo(to.into())), change(to, ChangeKind::MovedFrom(path.into()))]),
            // A copy has two paths too: the copy is a new file, its source stays.
            Some('C') => parts.next().map_or_else(Vec::new, |to| vec![change(to, ChangeKind::Added)]),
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
                if let ChangeKind::MovedTo(to) = std::mem::replace(&mut out[i].kind, ChangeKind::Added) {
                    out.iter_mut().filter(|c| c.rel == to).for_each(|c| c.kind = ChangeKind::Added);
                }
            }
            None => out.push(Change { rel, kind: ChangeKind::Added }),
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
    out.retain(|c| !crate::atomic::is_backup(&c.rel));
    out.sort_by(|a, b| a.rel.cmp(&b.rel));
    out.dedup_by(|a, b| a.rel == b.rel);
    Ok(out)
}

/// The changes of the checkout `dir` against the commit `base`; with none, against no file: each
/// file is new then (FILES-114). A changed submodule gives the changes of its files against the
/// commit that `base` records for it (FILES-111, FILES-113).
pub(super) fn changes_at(dir: &Path, base: Option<&str>) -> Result<Vec<Change>, String> {
    let base = match base {
        Some(b) => b.to_string(),
        None => super::submodule::empty_tree(dir)?,
    };
    // `--ignore-submodules=none`: a submodule with changes that are not committed, or with files
    // that git does not track, is a change too.
    let args = [PLAIN[0], PLAIN[1], "diff", "--raw", "-z", "-M", "--no-abbrev", "--ignore-submodules=none", &base, "--", ".", NO_BACKUPS];
    let (found, links) = parse(&git(dir, &args, LIMIT)?);
    Ok(with_new(super::submodule::expand(dir, found, links), untracked(dir)?))
}

/// The diff of the worktree against the base `to` (none: `default_base`), with the text of each new
/// file, up to `max` chars (FILES-93).
pub fn diff(wt: &Path, max: usize, to: Option<&str>) -> String {
    let Ok(base) = base(wt, to) else { return String::new() };
    // FILES-116: the changes of the files of a submodule against its recorded commit.
    let args = [PLAIN[0], PLAIN[1], "diff", "--no-renames", "--submodule=diff", &base, "--", ".", NO_BACKUPS];
    let mut out = git(wt, &args, LIMIT).unwrap_or_default();
    for f in untracked(wt).unwrap_or_default() {
        let text = std::fs::read_to_string(wt.join(&f)).unwrap_or_default();
        out.push_str(&format!("\n--- new file {f}\n{text}"));
        if out.len() >= max {
            break;
        }
    }
    out.chars().take(max).collect()
}

impl Tree {
    /// The folder whose changes the changed view shows, from the repo root: the worktree of the
    /// session, or the main checkout (the empty path) for agent session 0 (FILES-81).
    pub fn changes_dir(&self) -> Option<PathBuf> {
        self.worktree.clone().or_else(|| self.main_checkout.then(PathBuf::new))
    }

    /// The rows of a worktree view: the folders and files in the worktree, without the folder of the
    /// worktree itself.
    pub(super) fn worktree_rows(&self) -> Vec<Row> {
        let wt = if self.view == View::WorktreeChanged { self.changes_dir() } else { self.worktree.clone() };
        let Some(wt) = wt.as_deref() else { return Vec::new() };
        self.listing.bare().at(wt).map(|n| n.rows(&self.opened, wt, 0)).unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "worktree_tests.rs"]
mod tests;
