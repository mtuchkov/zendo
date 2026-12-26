//! The walks of the scans of the tree (FILES-79, FILES-103): the whole folder of a view, or after a
//! change one folder of it, with the same rules. `.gitignore`, `.git/info/exclude`, the global
//! gitignore and hidden files are skipped, and the files are the ones of the view.
//!
//! A walk keeps which folder on the disk each folder is: its device, its inode and its birth
//! time. The walk of a changed folder walks whole each folder in it that is new, or that is
//! another folder on the disk than the one of its name, as after `mv c c_old && mkdir c` or
//! `rm -r c && mkdir c`: what the walk knew under it goes (ADR 0036, decision 2). A folder that
//! stayed the same folder, as after `touch` or `chmod`, is not walked into: the walk of its folder
//! lists it, as it lists a file.
//!
//! The walks read the disk, so they are of the runtime, beside the watch of the tree that keeps
//! them (`tree_watch.rs`), and below the scans with git of the documents (`tree_git.rs`) (CORE-1).
use crate::atomic;
use crate::core::shared::tree::{Scan, Want};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use std::{fs, str};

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
    /// Which folder on the disk each folder is; none where the disk did not tell.
    ids: BTreeMap<PathBuf, Option<Id>>,
}

/// Which folder on the disk a folder is: a folder made again after its removal, or moved to its
/// place, is another folder with the same name; a change of its times or of its rights is not.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Id {
    dev: u64,
    ino: u64,
    /// The birth time, where the file system keeps it: a new folder can get the inode of one that
    /// went.
    born: Option<SystemTime>,
}

/// One folder walked again after a change: what it holds, and the whole of its new folders.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub folder: PathBuf,
    /// The folder is not there any more.
    pub gone: bool,
    /// The files and folders in the folder, and all under its new folders; the folder too.
    found: Walked,
    /// The folders in the folder that are new or another folder on the disk than the one of their
    /// name, walked whole: what the walk knew under them goes.
    whole: Vec<PathBuf>,
}

impl Walk {
    /// The walk of the scan `scan`; none for a scan that walks nothing. The walk of the changed
    /// view is the walk of its worktree: its folders are the ones to watch.
    pub fn of(scan: &Scan) -> Option<Walk> {
        let walk = |base: &Path, parents, keep, dirs| {
            Some(Walk {
                root: scan.root.clone(),
                base: base.to_path_buf(),
                parents,
                keep,
                dirs,
            })
        };
        match &scan.want {
            Want::Under { under, text } => {
                let base = under.strip_prefix(&scan.root).unwrap_or(Path::new(""));
                walk(
                    base,
                    true,
                    if *text {
                        Keep::MarkdownAndText
                    } else {
                        Keep::Markdown
                    },
                    *text,
                )
            }
            Want::Text { worktree: None } => walk(Path::new(""), true, Keep::Text, true),
            Want::Text { worktree: Some(wt) }
            | Want::Worktree { worktree: Some(wt) }
            | Want::Changes { worktree: wt, .. } => walk(wt, false, Keep::Text, false),
            Want::Worktree { worktree: None } => None,
        }
    }

    /// The whole folder of the view.
    pub fn all(&self) -> Walked {
        self.walk(self.builder(), |_| true)
    }

    /// The folders that the view shows of `walked`: none, or each folder but the root.
    pub fn dirs(&self, walked: &Walked) -> Vec<PathBuf> {
        if !self.dirs {
            return Vec::new();
        }
        walked
            .folders
            .iter()
            .filter(|f| !f.as_os_str().is_empty())
            .cloned()
            .collect()
    }

    /// The folder `folder` walked again: its files and folders, and the whole of each folder in it
    /// that `known` does not know as the same folder on the disk: a new one, or one that came in
    /// the place of a folder with its name.
    fn folder(&self, folder: &Path, known: &BTreeMap<PathBuf, Option<Id>>) -> Part {
        let at = self.root.join(folder);
        if !at.is_dir() {
            return Part {
                folder: folder.to_path_buf(),
                gone: true,
                found: Walked::default(),
                whole: Vec::new(),
            };
        }
        let depth = folder
            .strip_prefix(&self.base)
            .map_or(0, |rel| rel.components().count());
        let mut builder = self.builder();
        builder.max_depth(Some(depth + 1));
        let near = at.clone();
        let mut found = self.walk(builder, move |p| {
            near.starts_with(p) || p.parent() == Some(near.as_path())
        });
        let new: Vec<PathBuf> = found
            .folders
            .iter()
            .filter(|f| f.parent() == Some(folder) && known.get(*f) != found.ids.get(*f))
            .cloned()
            .collect();
        for dir in &new {
            let under = self.root.join(dir);
            let more = self.walk(self.builder(), move |p| {
                under.starts_with(p) || p.starts_with(&under)
            });
            found.add(more, |p| p.starts_with(dir));
        }
        found.retain(|p| p.starts_with(folder));
        Part {
            folder: folder.to_path_buf(),
            gone: false,
            found,
            whole: new,
        }
    }

    /// Walks the folders `folders` of `walked` again after a change, and puts what it found in
    /// place: true when the folders changed, and the folders walked whole, which need a watch of
    /// their own again.
    pub fn again(&self, walked: &mut Walked, folders: &BTreeSet<PathBuf>) -> (bool, Vec<PathBuf>) {
        let mut whole = Vec::new();
        // `patch` puts the folders of each walk in place: the next walk knows them.
        let changed = folders.iter().fold(false, |changed, folder| {
            let part = self.folder(folder, &walked.ids);
            whole.extend(part.whole.iter().cloned());
            walked.patch(part) | changed
        });
        (changed, whole)
    }

    fn builder(&self) -> ignore::WalkBuilder {
        let mut builder = ignore::WalkBuilder::new(self.root.join(&self.base));
        builder
            .hidden(true)
            .git_ignore(true)
            .git_global(true)
            .git_exclude(true)
            .require_git(false)
            .parents(self.parents);
        builder
    }

    /// The files and the folders of a walk that goes only where `into` says, relative to the root.
    fn walk(
        &self,
        mut builder: ignore::WalkBuilder,
        into: impl Fn(&Path) -> bool + Send + Sync + 'static,
    ) -> Walked {
        let start = self.root.join(&self.base);
        builder.filter_entry(move |e| e.path() == start || into(e.path()));
        let mut walked = Walked::default();
        for e in builder.build().flatten() {
            let Ok(rel) = e.path().strip_prefix(&self.root) else {
                continue;
            };
            match e.file_type() {
                Some(t) if t.is_dir() && rel.starts_with(&self.base) => {
                    walked
                        .ids
                        .insert(rel.to_path_buf(), e.metadata().ok().map(|m| Id::of(&m)));
                    walked.folders.push(rel.to_path_buf());
                }
                Some(t) if t.is_file() && self.keeps(e.path()) => {
                    walked.files.push(rel.to_path_buf())
                }
                _ => {}
            }
        }
        sorted(&mut walked.files);
        sorted(&mut walked.folders);
        walked
    }

    fn keeps(&self, p: &Path) -> bool {
        let md = || p.extension().is_some_and(|e| e == "md");
        let kept = match self.keep {
            Keep::Markdown => md(),
            Keep::MarkdownAndText => md() || is_text(p),
            Keep::Text => is_text(p),
        };
        kept && !atomic::is_backup(p)
    }
}

impl Walked {
    /// The folder of the walk that holds `path`, from `root`.
    pub fn folder_of(&self, root: &Path, path: &Path) -> Option<PathBuf> {
        let folder = path.parent()?.strip_prefix(root).ok()?;
        self.folders
            .binary_search_by(|f| f.as_path().cmp(folder))
            .is_ok()
            .then(|| folder.to_path_buf())
    }

    /// The folders of the walk that hold `paths`, from `root`: the folders that a change walks again.
    pub fn folders_of(&self, root: &Path, paths: &BTreeSet<PathBuf>) -> BTreeSet<PathBuf> {
        paths
            .iter()
            .filter_map(|p| self.folder_of(root, p))
            .collect()
    }

    /// Puts the folder that `part` walked again in place of what the walk knew of it; true when
    /// the folders changed.
    fn patch(&mut self, part: Part) -> bool {
        let (folder, before) = (&part.folder, self.folders.len());
        if part.gone {
            self.retain(|p| !p.starts_with(folder));
            return self.folders.len() != before;
        }
        let now: BTreeSet<&PathBuf> = part.found.folders.iter().collect();
        let went: Vec<PathBuf> = self
            .folders
            .iter()
            .filter(|f| f.parent() == Some(folder) && !now.contains(f))
            .cloned()
            .collect();
        let gone = |p: &Path| went.iter().chain(&part.whole).any(|w| p.starts_with(w));
        let under_whole = |folders: &[PathBuf]| {
            folders
                .iter()
                .filter(|f| part.whole.iter().any(|w| f.starts_with(w)))
                .cloned()
                .collect::<Vec<_>>()
        };
        let (was, came) = (under_whole(&self.folders), under_whole(&part.found.folders));
        self.files.retain(|f| f.parent() != Some(folder.as_path()));
        self.retain(|p| !gone(p));
        self.add(part.found, |_| true);
        !went.is_empty() || was != came || self.folders.len() != before
    }

    /// Keeps only the files and folders that `keep` keeps.
    fn retain(&mut self, keep: impl Fn(&Path) -> bool) {
        self.files.retain(|f| keep(f));
        self.folders.retain(|f| keep(f));
        self.ids.retain(|f, _| keep(f));
    }

    /// Adds the files and folders of `other` that `take` takes.
    fn add(&mut self, mut other: Walked, take: impl Fn(&Path) -> bool) {
        other.retain(take);
        self.files.extend(other.files);
        self.folders.extend(other.folders);
        self.ids.extend(other.ids);
        sorted(&mut self.files);
        sorted(&mut self.folders);
    }
}

impl Id {
    fn of(meta: &Metadata) -> Id {
        use std::os::unix::fs::MetadataExt;
        Id {
            dev: meta.dev(),
            ino: meta.ino(),
            born: meta.created().ok(),
        }
    }
}

fn sorted(paths: &mut Vec<PathBuf>) {
    paths.sort();
    paths.dedup();
}

/// The text view lists a file up to this size.
const TEXT_MAX: u64 = 2 << 20;

/// A text file: not too large, and its head is UTF-8 without a NUL byte.
pub fn is_text(p: &Path) -> bool {
    use std::io::Read;
    let small = fs::metadata(p).is_ok_and(|m| m.len() <= TEXT_MAX);
    let mut head = Vec::with_capacity(4096);
    let read = small
        && fs::File::open(p)
            .and_then(|f| f.take(4096).read_to_end(&mut head))
            .is_ok();
    // A char may be cut at the end of the head: that is no error.
    read && !head.contains(&0)
        && str::from_utf8(&head).map_or_else(|e| e.error_len().is_none(), |_| true)
}

#[cfg(test)]
#[path = "tree_walk_tests.rs"]
mod tests;
