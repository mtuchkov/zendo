//! The facts of the disk of the file of a tab (docs/zendo/panes/tab-colors.md: TABS-21, TABS-22):
//! the runtime looks at the disk of the checkout of the session, with no program, and tells the
//! core, which makes of them whose the file is (`core::docs::tabs::whose::whose`).
//!
//! The facts of a file in the checkout: whether it is in the `.git` folder of the checkout; the
//! `.git` of the outermost folder between the checkout and the file that has one of its own: a
//! `.git` file whose `gitdir:` names a folder with a `commondir` file, or a folder in a folder
//! `worktrees`, is a linked worktree (`git worktree add` makes `<git dir>/worktrees/<name>`); any
//! other `.git` file is as git keeps a submodule (`<git dir>/modules/<name>`); a `.git` folder is
//! listed where `.gitmodules` of the checkout names its folder, as git before 1.7.8 made a
//! submodule. The look reads where the `.git` file points, not the name of the folder.
//!
//! A file is ignored when it is there and git ignores it: the walk of the tree keeps the same rules
//! (`.gitignore` of each folder, `.git/info/exclude`, the global gitignore), but no hidden file is
//! skipped and no `.ignore` file of other tools counts. The rules only: git's index is not read, so
//! a tracked file that a rule matches is ignored too.
//!
//! The paths are taken without `.` and `name/..` first, with no look at the disk.
//!
//! The answer lists the files of the rules of git that the facts depend on, there or not: the
//! `.gitignore` of the checkout and of each folder down to each file, the exclude file of git,
//! `.gitmodules` and the global gitignore. The look of the core stamps them, and an edit of one
//! asks again, also while the tree does not show (TABS-22).
use crate::core::app::Ticket;
use crate::core::docs;
use crate::core::docs::{WhoseFacts as Facts, WhoseFiles as Files, WhoseNested as Nested};
use crate::text::paths::lexical;
use ignore::gitignore;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The answer to the question `ticket` of the tabs of agent session `session`: the news of the tabs,
/// which `perform` gives to the docs group (COMP-6).
/// `global`: the global gitignore of the user counts, as the context of the runtime says.
pub(in crate::runtime) fn perform(
    session: usize,
    ticket: Ticket,
    files: Files,
    global: bool,
) -> docs::TabsNews {
    let facts = files
        .tabs
        .iter()
        .map(|(_, file)| facts(&files.checkout, file, global))
        .collect();
    let rules = rules(
        &files.checkout,
        files.tabs.iter().map(|(_, file)| file),
        global,
    );
    docs::TabsNews::Whose {
        session,
        ticket,
        files,
        facts,
        rules,
    }
}

/// The files of the rules of git that the facts of `files` in `checkout` depend on, there or
/// not, in path order; `global`: the global gitignore of the user too.
pub(in crate::runtime) fn rules<'a>(
    checkout: &Path,
    files: impl Iterator<Item = &'a PathBuf>,
    global: bool,
) -> Vec<PathBuf> {
    let checkout = lexical(checkout);
    let rels: Vec<PathBuf> = files
        .filter_map(|file| {
            lexical(file)
                .strip_prefix(&checkout)
                .ok()
                .and_then(Path::parent)
                .map(Path::to_path_buf)
        })
        .collect();
    let folders = rels
        .iter()
        .flat_map(|rel| rel.ancestors())
        .map(|folder| checkout.join(folder).join(".gitignore"));
    let fixed = [
        Some(checkout.join(".gitmodules")),
        exclude_file(&checkout),
        global.then(gitignore::gitconfig_excludes_path).flatten(),
    ];
    let all: BTreeSet<PathBuf> = folders.chain(fixed.into_iter().flatten()).collect();
    all.into_iter().collect()
}

/// The exclude file of git for `checkout`: in its `.git` folder, or for a worktree in the git
/// folder of its repository, which `commondir` names.
fn exclude_file(checkout: &Path) -> Option<PathBuf> {
    let git = checkout.join(".git");
    let dir = if git.is_dir() { git } else { gitdir(checkout)? };
    let common = fs::read_to_string(dir.join("commondir"))
        .ok()
        .map(|c| lexical(&dir.join(c.trim())));
    Some(common.unwrap_or(dir).join("info/exclude"))
}

/// The git folder that the `.git` file of the folder `at` names.
fn gitdir(at: &Path) -> Option<PathBuf> {
    let text = fs::read_to_string(at.join(".git")).ok()?;
    text.lines()
        .find_map(|line| line.strip_prefix("gitdir:"))
        .map(|dir| at.join(dir.trim()))
}

/// The facts of the disk of the file `file` for the checkout `checkout`; `global`: the global
/// gitignore of the user counts, as it does for git. A file outside the checkout has none.
pub(in crate::runtime) fn facts(checkout: &Path, file: &Path, global: bool) -> Facts {
    let (checkout, file) = (lexical(checkout), lexical(file));
    let Ok(rel) = file.strip_prefix(&checkout) else {
        return Facts::default();
    };
    // The folders between the checkout and the file, the outermost first.
    let mut folders: Vec<&Path> = rel
        .parent()
        .map(|p| {
            p.ancestors()
                .filter(|a| !a.as_os_str().is_empty())
                .collect()
        })
        .unwrap_or_default();
    folders.reverse();
    let nested = folders
        .into_iter()
        .find_map(|folder| repository(&checkout, folder));
    Facts {
        inside: true,
        in_git: rel.starts_with(".git"),
        nested,
        ignored: file.is_file() && ignored(&checkout, &file, global),
    }
}

/// The `.git` of the folder `folder` of the checkout, also as a link; none for a folder without
/// one.
fn repository(checkout: &Path, folder: &Path) -> Option<Nested> {
    let at = checkout.join(folder);
    let meta = fs::metadata(at.join(".git")).ok()?;
    if meta.is_dir() {
        return Some(if submodule(checkout, folder) {
            Nested::Listed
        } else {
            Nested::Unlisted
        });
    }
    Some(if worktree(&gitdir(&at)?) {
        Nested::Worktree
    } else {
        Nested::GitFile
    })
}

/// The git dir `gitdir` is the one of a linked worktree.
fn worktree(gitdir: &Path) -> bool {
    gitdir.join("commondir").is_file()
        || gitdir
            .parent()
            .and_then(Path::file_name)
            .is_some_and(|name| name == "worktrees")
}

/// `.gitmodules` of the checkout names the folder `folder` as the path of a submodule, also in
/// quotes or with a `/` at its end.
fn submodule(checkout: &Path, folder: &Path) -> bool {
    let text = fs::read_to_string(checkout.join(".gitmodules")).unwrap_or_default();
    let value = |p: &str| PathBuf::from(p.trim().trim_matches('"').trim_end_matches('/'));
    let path = |line: &str| {
        line.trim()
            .strip_prefix("path")
            .and_then(|rest| rest.trim_start().strip_prefix('='))
            .map(value)
    };
    text.lines().filter_map(path).any(|p| p == folder)
}

/// Git ignores `file`: the walk from the checkout, which goes only into the folders that hold
/// it, does not reach it.
fn ignored(checkout: &Path, file: &Path, global: bool) -> bool {
    let target = file.to_path_buf();
    let mut builder = ignore::WalkBuilder::new(checkout);
    builder
        .hidden(false)
        .ignore(false)
        .git_ignore(true)
        .git_global(global)
        .git_exclude(true)
        .require_git(false)
        .parents(false)
        .follow_links(true);
    builder.filter_entry(move |e| target.starts_with(e.path()));
    !builder.build().flatten().any(|e| e.path() == file)
}

#[cfg(test)]
#[path = "tab_whose_tests.rs"]
mod tests;
