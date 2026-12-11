//! The walks of the scans of the tree (FILES-79, FILES-103): the whole folder of a view, or after a
//! change one folder of it, with the same rules. `.gitignore`, `.git/info/exclude`, the global
//! gitignore and hidden files are skipped, and the files are the ones of the view.
use super::{Scan, Want, is_text};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Which files a walk keeps.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Keep {
    Markdown,
    MarkdownAndText,
    Text,
}

/// The walk of a view: where it starts and what it keeps.
#[derive(Clone, Debug, PartialEq)]
pub struct Walk {
    /// The repository root: the paths are relative to it.
    root: PathBuf,
    /// The folder where the walk starts, relative to the root.
    base: PathBuf,
    /// The rules of `.gitignore` of the folders above the start hold too.
    parents: bool,
    keep: Keep,
    /// The view shows the folders.
    dirs: bool,
}

/// What a walk found, relative to the root.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Walked {
    /// The files of the view, in path order.
    pub files: Vec<PathBuf>,
    /// Each folder that the walk went into, its start too, in path order: the folders to watch.
    pub folders: Vec<PathBuf>,
}

/// One folder walked again after a change: its files, its folders and the new ones under it.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub folder: PathBuf,
    /// The folder is not there any more.
    pub gone: bool,
    /// The files in the folder, and the files under its new folders.
    pub files: Vec<PathBuf>,
    /// The folder, the folders in it, and the folders under its new folders.
    pub folders: Vec<PathBuf>,
    /// The folders in it that the walk did not know, walked whole: what the walk knew under them
    /// goes, because another folder may have taken their place.
    pub whole: Vec<PathBuf>,
}

impl Walk {
    /// The walk of the scan `scan`; none for a scan that walks nothing. The walk of the changed
    /// view is the walk of its worktree: its folders are the ones to watch.
    pub fn of(scan: &Scan) -> Option<Walk> {
        let walk = |base: &Path, parents, keep, dirs| Some(Walk { root: scan.root.clone(), base: base.to_path_buf(), parents, keep, dirs });
        match &scan.want {
            Want::Under { under, text } => {
                let base = under.strip_prefix(&scan.root).unwrap_or(Path::new(""));
                walk(base, true, if *text { Keep::MarkdownAndText } else { Keep::Markdown }, *text)
            }
            Want::Text { worktree: None } => walk(Path::new(""), true, Keep::Text, true),
            Want::Text { worktree: Some(wt) } | Want::Worktree { worktree: Some(wt) } | Want::Changes { worktree: wt, .. } => walk(wt, false, Keep::Text, false),
            Want::Worktree { worktree: None } => None,
        }
    }

    /// The whole folder of the view.
    pub fn all(&self) -> Walked {
        let (files, folders) = self.walk(self.builder(), |_| true);
        Walked { files, folders }
    }

    /// The folders that the view shows of `walked`: none, or each folder but the root.
    pub fn dirs(&self, walked: &Walked) -> Vec<PathBuf> {
        if !self.dirs {
            return Vec::new();
        }
        walked.folders.iter().filter(|f| !f.as_os_str().is_empty()).cloned().collect()
    }

    /// The folder `folder` walked again: its files and folders, and the whole of each folder in it
    /// that is not in `known`.
    pub fn folder(&self, folder: &Path, known: &BTreeSet<PathBuf>) -> Part {
        let at = self.root.join(folder);
        if !at.is_dir() {
            return Part { folder: folder.to_path_buf(), gone: true, files: Vec::new(), folders: Vec::new(), whole: Vec::new() };
        }
        let depth = folder.strip_prefix(&self.base).map_or(0, |rel| rel.components().count());
        let mut builder = self.builder();
        builder.max_depth(Some(depth + 1));
        let near = at.clone();
        let (mut files, mut folders) = self.walk(builder, move |p| near.starts_with(p) || p.parent() == Some(near.as_path()));
        let new: Vec<PathBuf> = folders.iter().filter(|f| f.parent() == Some(folder) && !known.contains(*f)).cloned().collect();
        for dir in &new {
            let (dir, under) = (dir.clone(), self.root.join(dir));
            let (more_files, more_folders) = self.walk(self.builder(), move |p| under.starts_with(p) || p.starts_with(&under));
            files.extend(more_files.into_iter().filter(|f| f.starts_with(&dir)));
            folders.extend(more_folders.into_iter().filter(|f| f.starts_with(&dir)));
        }
        let mine = |p: &PathBuf| p.starts_with(folder);
        files.retain(mine);
        folders.retain(|f| mine(f));
        sorted(&mut files);
        sorted(&mut folders);
        Part { folder: folder.to_path_buf(), gone: false, files, folders, whole: new }
    }

    fn builder(&self) -> ignore::WalkBuilder {
        let mut builder = ignore::WalkBuilder::new(self.root.join(&self.base));
        builder.hidden(true).git_ignore(true).git_global(true).git_exclude(true).require_git(false).parents(self.parents);
        builder
    }

    /// The files and the folders of a walk that goes only where `into` says, relative to the root.
    fn walk(&self, mut builder: ignore::WalkBuilder, into: impl Fn(&Path) -> bool + Send + Sync + 'static) -> (Vec<PathBuf>, Vec<PathBuf>) {
        let start = self.root.join(&self.base);
        builder.filter_entry(move |e| e.path() == start || into(e.path()));
        let (mut files, mut folders) = (Vec::new(), Vec::new());
        for e in builder.build().flatten() {
            let Ok(rel) = e.path().strip_prefix(&self.root) else { continue };
            match e.file_type() {
                Some(t) if t.is_dir() && rel.starts_with(&self.base) => folders.push(rel.to_path_buf()),
                Some(t) if t.is_file() && self.keeps(e.path()) => files.push(rel.to_path_buf()),
                _ => {}
            }
        }
        sorted(&mut files);
        sorted(&mut folders);
        (files, folders)
    }

    fn keeps(&self, p: &Path) -> bool {
        let md = || p.extension().is_some_and(|e| e == "md");
        let kept = match self.keep {
            Keep::Markdown => md(),
            Keep::MarkdownAndText => md() || is_text(p),
            Keep::Text => is_text(p),
        };
        kept && !crate::atomic::is_backup(p)
    }
}

impl Walked {
    /// The folders that the walk knows, but the paths of `touched`: a folder whose own path
    /// changed may be another folder now, so a walk of its parent walks it whole (FILES-103).
    pub fn known_but(&self, touched: &BTreeSet<PathBuf>) -> BTreeSet<PathBuf> {
        self.folders.iter().filter(|f| !touched.contains(*f)).cloned().collect()
    }

    /// Puts the folder that `part` walked again in place of what the walk knew of it; true when
    /// the folders changed.
    pub fn patch(&mut self, part: Part) -> bool {
        let (folder, before) = (&part.folder, self.folders.clone());
        if part.gone {
            self.files.retain(|f| !f.starts_with(folder));
            self.folders.retain(|f| !f.starts_with(folder));
            return self.folders != before;
        }
        // The folders in it that went, and the ones walked whole: what the walk knew under them goes.
        let now: BTreeSet<&PathBuf> = part.folders.iter().collect();
        let went: Vec<&PathBuf> = self.folders.iter().filter(|f| f.parent() == Some(folder) && !now.contains(f)).chain(&part.whole).collect();
        let gone = |p: &PathBuf| went.iter().any(|w| p.starts_with(w));
        let (files, folders) = (self.files.iter().filter(|f| f.parent() != Some(folder) && !gone(f)).cloned().collect::<Vec<_>>(), self.folders.iter().filter(|f| !gone(f)).cloned().collect::<Vec<_>>());
        (self.files, self.folders) = (files, folders);
        self.files.extend(part.files);
        self.folders.extend(part.folders);
        sorted(&mut self.files);
        sorted(&mut self.folders);
        self.folders != before
    }

}

fn sorted(paths: &mut Vec<PathBuf>) {
    paths.sort();
    paths.dedup();
}

#[cfg(test)]
#[path = "walk_tests.rs"]
mod tests;
