//! Whose file a tab shows (docs/zendo/panes/tab-colors.md: TABS-21, TABS-22): the runtime looks at
//! the disk of the checkout of the session, with no program, and tells the core.
//!
//! A folder between the checkout and the file that has a `.git` of its own is another repository,
//! and the outermost such folder decides:
//!
//! - A `.git` file whose `gitdir:` names a folder with a `commondir` file, or a folder in a folder
//!   `worktrees`, is a linked worktree (`git worktree add` makes `<git dir>/worktrees/<name>`):
//!   another checkout, outside (TABS-21).
//! - Any other `.git` file is a submodule, whose git dir git keeps in `<git dir>/modules/<name>`:
//!   foreign (TABS-22).
//! - A `.git` folder is a submodule where `.gitmodules` of the checkout names its folder, as git
//!   before 1.7.8 made it: foreign; else a clone of its own: another checkout, outside.
//!
//! The rule reads where the `.git` file points, not the name of the folder, so a worktree in any
//! folder is another checkout, also where git ignores its folder, as `.worktrees/<id>`.
//!
//! A file of the `.git` folder of the checkout is foreign. In no other repository, a file is
//! foreign when git ignores it: the walk of the tree keeps the same rules (`.gitignore` of each
//! folder, `.git/info/exclude`, the global gitignore), but no hidden file is skipped and no
//! `.ignore` file of other tools counts. The rules only: git's index is not read, so a tracked file
//! that a rule matches shows foreign too.
//!
//! The paths are taken without `.` and `name/..` first, with no look at the disk.
//!
//! The answer lists the files of the rules of git that the classes depend on, there or not: the
//! `.gitignore` of the checkout and of each folder down to each file, the exclude file of git,
//! `.gitmodules` and the global gitignore. The look of the core stamps them, and an edit of one
//! asks again, also while the tree does not show (TABS-22).
use crate::core::app::{Msg, Ticket};
use crate::core::tabs::whose::{Files, Whose};
use crate::core::app::version::lexical;
use std::path::{Path, PathBuf};

/// The answer to the question `ticket` of the tabs of agent session `session`.
/// `global`: the global gitignore of the user counts, as the context of the runtime says.
pub(super) fn perform(session: usize, ticket: Ticket, files: Files, global: bool) -> Msg {
    let whose = files.tabs.iter().map(|(_, file)| whose(&files.checkout, file, global)).collect();
    let rules = rules(&files.checkout, files.tabs.iter().map(|(_, file)| file), global);
    Msg::TabsWhose { session, ticket, files, whose, rules }
}

/// The files of the rules of git that the classes of `files` in `checkout` depend on, there or
/// not, in path order; `global`: the global gitignore of the user too.
pub(super) fn rules<'a>(checkout: &Path, files: impl Iterator<Item = &'a PathBuf>, global: bool) -> Vec<PathBuf> {
    let checkout = lexical(checkout);
    let rels: Vec<PathBuf> = files.filter_map(|file| lexical(file).strip_prefix(&checkout).ok().and_then(Path::parent).map(Path::to_path_buf)).collect();
    let folders = rels.iter().flat_map(|rel| rel.ancestors()).map(|folder| checkout.join(folder).join(".gitignore"));
    let fixed = [Some(checkout.join(".gitmodules")), exclude_file(&checkout), global.then(ignore::gitignore::gitconfig_excludes_path).flatten()];
    let all: std::collections::BTreeSet<PathBuf> = folders.chain(fixed.into_iter().flatten()).collect();
    all.into_iter().collect()
}

/// The exclude file of git for `checkout`: in its `.git` folder, or for a worktree in the git
/// folder of its repository, which `commondir` names.
fn exclude_file(checkout: &Path) -> Option<PathBuf> {
    let git = checkout.join(".git");
    let dir = if git.is_dir() { git } else { gitdir(checkout)? };
    let common = std::fs::read_to_string(dir.join("commondir")).ok().map(|c| lexical(&dir.join(c.trim())));
    Some(common.unwrap_or(dir).join("info/exclude"))
}

/// The git folder that the `.git` file of the folder `at` names.
fn gitdir(at: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(at.join(".git")).ok()?;
    text.lines().find_map(|line| line.strip_prefix("gitdir:")).map(|dir| at.join(dir.trim()))
}

/// Whose the file `file` is for the checkout `checkout`; `global`: the global gitignore of the
/// user counts, as it does for git. A file that is not there is ours: the disk tells nothing of it.
pub(super) fn whose(checkout: &Path, file: &Path, global: bool) -> Whose {
    let (checkout, file) = (lexical(checkout), lexical(file));
    let Ok(rel) = file.strip_prefix(&checkout) else { return Whose::Outside };
    if rel.starts_with(".git") {
        return Whose::Foreign;
    }
    // The folders between the checkout and the file, the outermost first.
    let mut folders: Vec<&Path> = rel.parent().map(|p| p.ancestors().filter(|a| !a.as_os_str().is_empty()).collect()).unwrap_or_default();
    folders.reverse();
    if let Some(other) = folders.into_iter().find_map(|folder| repository(&checkout, folder)) {
        return other;
    }
    if file.is_file() && ignored(&checkout, &file, global) { Whose::Foreign } else { Whose::Ours }
}

/// Whose a file is in the folder `folder` of the checkout, when the folder has a `.git` of its
/// own, also as a link; none for a folder without one.
fn repository(checkout: &Path, folder: &Path) -> Option<Whose> {
    let at = checkout.join(folder);
    let meta = std::fs::metadata(at.join(".git")).ok()?;
    if meta.is_dir() {
        return Some(if submodule(checkout, folder) { Whose::Foreign } else { Whose::Outside });
    }
    Some(if worktree(&gitdir(&at)?) { Whose::Outside } else { Whose::Foreign })
}

/// The git dir `gitdir` is the one of a linked worktree.
fn worktree(gitdir: &Path) -> bool {
    gitdir.join("commondir").is_file() || gitdir.parent().and_then(Path::file_name).is_some_and(|name| name == "worktrees")
}

/// `.gitmodules` of the checkout names the folder `folder` as the path of a submodule, also in
/// quotes or with a `/` at its end.
fn submodule(checkout: &Path, folder: &Path) -> bool {
    let text = std::fs::read_to_string(checkout.join(".gitmodules")).unwrap_or_default();
    let value = |p: &str| PathBuf::from(p.trim().trim_matches('"').trim_end_matches('/'));
    let path = |line: &str| line.trim().strip_prefix("path").and_then(|rest| rest.trim_start().strip_prefix('=')).map(value);
    text.lines().filter_map(path).any(|p| p == folder)
}

/// Git ignores `file`: the walk from the checkout, which goes only into the folders that hold
/// it, does not reach it.
fn ignored(checkout: &Path, file: &Path, global: bool) -> bool {
    let target = file.to_path_buf();
    let mut builder = ignore::WalkBuilder::new(checkout);
    builder.hidden(false).ignore(false).git_ignore(true).git_global(global).git_exclude(true).require_git(false).parents(false).follow_links(true);
    builder.filter_entry(move |e| target.starts_with(e.path()));
    !builder.build().flatten().any(|e| e.path() == file)
}

#[cfg(test)]
#[path = "tab_whose_tests.rs"]
mod tests;
