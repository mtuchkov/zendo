//! The files and the folders of the tree, and what the tree makes of them: the folder tree and the
//! lower-case paths of the file name filter. They are made once for each change of the files or the
//! folders, not in each frame (BUDGET-1).
use super::{Kind, Row};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

/// The files and the folders of the tree. `files_mut` and `dirs_mut` are the only ways to change
/// them, and each of them drops what was made of the old files and folders.
#[derive(Default)]
pub struct Listing {
    files: Vec<PathBuf>,
    dirs: Vec<PathBuf>,
    made: Made,
    /// How many times the folder trees and the lower-case paths were made.
    #[cfg(test)]
    built: std::cell::Cell<usize>,
}

/// What the tree makes of the files and the folders, when it needs it first.
#[derive(Default)]
struct Made {
    /// The folder tree of the files and the folders: the docs and the text views.
    full: OnceCell<Node>,
    /// The folder tree of the files alone: the worktree views and the open main materials.
    bare: OnceCell<Node>,
    /// The path and the file name of each file in lower case, in the order of the files.
    lower: OnceCell<Vec<(String, String)>>,
    /// The rows of the last file name filter, with its text and its `[.*]`.
    found: RefCell<Option<Found>>,
}

/// A file name filter, its `[.*]`, and its rows.
type Found = (String, bool, Rc<[Row]>);

impl Listing {
    pub fn files(&self) -> &[PathBuf] {
        &self.files
    }

    pub fn dirs(&self) -> &[PathBuf] {
        &self.dirs
    }

    pub fn files_mut(&mut self) -> &mut Vec<PathBuf> {
        self.made = Made::default();
        &mut self.files
    }

    pub fn dirs_mut(&mut self) -> &mut Vec<PathBuf> {
        self.made = Made::default();
        &mut self.dirs
    }

    pub fn set(&mut self, files: Vec<PathBuf>, dirs: Vec<PathBuf>) {
        (*self.files_mut(), *self.dirs_mut()) = (files, dirs);
    }

    /// The folder tree of the files and the folders.
    pub fn full(&self) -> &Node {
        self.made.full.get_or_init(|| self.count(Node::new(&self.files, &self.dirs)))
    }

    /// The folder tree of the files alone.
    pub fn bare(&self) -> &Node {
        self.made.bare.get_or_init(|| self.count(Node::new(&self.files, &[])))
    }

    /// The path and the file name of each file in lower case, in the order of the files.
    pub fn lower(&self) -> &[(String, String)] {
        self.made.lower.get_or_init(|| {
            let lower = |f: &PathBuf| (f.to_string_lossy().to_lowercase(), f.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default());
            self.count(self.files.iter().map(lower).collect())
        })
    }

    /// The rows of the file name filter `q`, with `[.*]` on when `regex`: `make` makes them when
    /// the filter or the files changed since the last call.
    pub fn found(&self, q: &str, regex: bool, make: impl FnOnce() -> Vec<Row>) -> Rc<[Row]> {
        let last = self.made.found.borrow().as_ref().filter(|(text, re, _)| text == q && *re == regex).map(|(_, _, rows)| Rc::clone(rows));
        if let Some(rows) = last {
            return rows;
        }
        let rows: Rc<[Row]> = self.count(make()).into();
        *self.made.found.borrow_mut() = Some((q.to_string(), regex, Rc::clone(&rows)));
        rows
    }

    fn count<T>(&self, made: T) -> T {
        #[cfg(test)]
        self.built.set(self.built.get() + 1);
        made
    }

    #[cfg(test)]
    pub(super) fn built(&self) -> usize {
        self.built.get()
    }
}

/// A folder: its folders by name and its files.
#[derive(Default)]
pub struct Node {
    dirs: BTreeMap<String, Node>,
    files: Vec<String>,
}

impl Node {
    /// The folder tree of `files` and `dirs`, each a path from the folder of the tree.
    pub fn new(files: &[PathBuf], dirs: &[PathBuf]) -> Node {
        let mut root = Node::default();
        for d in dirs {
            d.iter().fold(&mut root, |node, part| node.dirs.entry(part.to_string_lossy().into_owned()).or_default());
        }
        for f in files {
            let parts: Vec<String> = f.iter().map(|c| c.to_string_lossy().into_owned()).collect();
            let (name, dirs) = parts.split_last().expect("a file has a name");
            let node = dirs.iter().fold(&mut root, |node, d| node.dirs.entry(d.clone()).or_default());
            node.files.push(name.clone());
        }
        root
    }

    /// The folder at `rel` from this one; None when it holds no file and no folder.
    pub fn at(&self, rel: &Path) -> Option<&Node> {
        rel.iter().try_fold(self, |node, part| node.dirs.get(part.to_string_lossy().as_ref()))
    }

    /// The rows of this folder, which is at `at` at `depth`: folders first, then files; a folder
    /// that holds one folder alone shows as one row with the other (`docs/notes`); an open folder
    /// shows its rows under it.
    pub fn rows(&self, opened: &BTreeSet<PathBuf>, at: &Path, depth: usize) -> Vec<Row> {
        let mut out = Vec::new();
        self.flatten(opened, at.to_path_buf(), depth, &mut out);
        out
    }

    fn flatten(&self, opened: &BTreeSet<PathBuf>, at: PathBuf, depth: usize, out: &mut Vec<Row>) {
        for (name, child) in &self.dirs {
            let (mut name, mut rel, mut child) = (name.clone(), at.join(name), child);
            while child.files.is_empty() && child.dirs.len() == 1 {
                let (n, c) = child.dirs.iter().next().expect("one child");
                name = format!("{name}/{n}");
                rel = rel.join(n);
                child = c;
            }
            let open = opened.contains(&rel);
            out.push(Row { rel: rel.clone(), name, depth, kind: Kind::Dir { open }, section: false });
            if open {
                child.flatten(opened, rel, depth + 1, out);
            }
        }
        out.extend(self.files.iter().map(|f| Row { rel: at.join(f), name: f.clone(), depth, kind: Kind::File, section: false }));
    }
}

#[cfg(test)]
#[path = "listing_tests.rs"]
mod tests;
