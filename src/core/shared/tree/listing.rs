//! The files and the folders of the tree, and what the tree makes of them: the folder tree and the
//! lower-case paths of the file name filter. The scan makes them for the text and the worktree
//! views, away from the UI loop; `update` makes the rest once for each change of the files or the
//! folders, not each frame (BUDGET-1, MODEL-3).
use super::{Kind, Row, Scanned, Want};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The files and the folders of the tree. `files_mut`, `dirs_mut`, `set` and `set_made` are the
/// only ways to change them, and each of them drops what was made of the old files and folders.
#[derive(Default)]
pub struct Listing {
    files: Vec<PathBuf>,
    dirs: Vec<PathBuf>,
    made: Made,
    /// The number of changes of the files and the folders: the rows of the tree compare it.
    rev: u64,
}

/// What the tree makes of the files and the folders: made by the scan, or by `update`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Made {
    /// The folder tree of the files and the folders: the docs and the text views.
    full: Option<Node>,
    /// The folder tree of the files alone: the worktree views and the open main materials.
    bare: Option<Node>,
    /// The path and the file name of each file in lower case, in the order of the files.
    lower: Option<Vec<(String, String)>>,
}

impl Made {
    /// What the text view needs of `files` and `dirs`.
    pub fn text(files: &[PathBuf], dirs: &[PathBuf]) -> Made {
        Made {
            full: Some(Node::new(files, dirs)),
            lower: Some(lower(files)),
            bare: None,
        }
    }

    /// What the worktree view needs of `files`.
    pub fn worktree(files: &[PathBuf]) -> Made {
        Made {
            bare: Some(Node::new(files, &[])),
            lower: Some(lower(files)),
            full: None,
        }
    }
}

impl Scanned {
    /// The answer with what its view makes of the files as the scan found them: the text view the
    /// tree of the files and the folders, a worktree view the tree of the files; both the
    /// lower-case paths (BUDGET-1). The docs view filters the files first, and the changed view
    /// has a few: the tree makes them.
    pub fn with_made(mut self) -> Scanned {
        self.made = match &self.scan.want {
            Want::Text { worktree: None } => Made::text(&self.files, &self.dirs),
            Want::Text { worktree: Some(_) } | Want::Worktree { .. } => Made::worktree(&self.files),
            Want::Under { .. } | Want::Changes { .. } => Made::default(),
        };
        self
    }
}

/// What a view of the tree needs to be made.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Need {
    pub full: bool,
    pub bare: bool,
    pub lower: bool,
}

/// The path and the file name of each file in lower case.
fn lower(files: &[PathBuf]) -> Vec<(String, String)> {
    files
        .iter()
        .map(|f| {
            (
                f.to_string_lossy().to_lowercase(),
                f.file_name()
                    .map(|n| n.to_string_lossy().to_lowercase())
                    .unwrap_or_default(),
            )
        })
        .collect()
}

impl Listing {
    pub fn files(&self) -> &[PathBuf] {
        &self.files
    }

    pub fn dirs(&self) -> &[PathBuf] {
        &self.dirs
    }

    pub fn files_mut(&mut self) -> &mut Vec<PathBuf> {
        self.changed(Made::default());
        &mut self.files
    }

    pub fn dirs_mut(&mut self) -> &mut Vec<PathBuf> {
        self.changed(Made::default());
        &mut self.dirs
    }

    pub fn set(&mut self, files: Vec<PathBuf>, dirs: Vec<PathBuf>) {
        self.set_made(files, dirs, Made::default());
    }

    /// The files and the folders of a scan, with what the scan made of exactly them.
    pub fn set_made(&mut self, files: Vec<PathBuf>, dirs: Vec<PathBuf>, made: Made) {
        (self.files, self.dirs) = (files, dirs);
        self.changed(made);
    }

    fn changed(&mut self, made: Made) {
        self.made = made;
        self.rev += 1;
    }

    /// The number of changes of the files and the folders.
    pub fn rev(&self) -> u64 {
        self.rev
    }

    /// Makes what `need` asks for and is not made yet.
    pub fn make(&mut self, need: Need) {
        let Made {
            full,
            bare,
            lower: low,
        } = &mut self.made;
        if need.full && full.is_none() {
            *full = Some(Node::new(&self.files, &self.dirs));
        }
        if need.bare && bare.is_none() {
            *bare = Some(Node::new(&self.files, &[]));
        }
        if need.lower && low.is_none() {
            *low = Some(lower(&self.files));
        }
    }

    /// What is made now.
    #[cfg(test)]
    pub(super) fn made(&self) -> &Made {
        &self.made
    }

    /// The folder tree of the files and the folders: the one made, or a new one.
    pub fn full(&self) -> Cow<'_, Node> {
        self.made.full.as_ref().map_or_else(
            || Cow::Owned(Node::new(&self.files, &self.dirs)),
            Cow::Borrowed,
        )
    }

    /// The folder tree of the files alone: the one made, or a new one.
    pub fn bare(&self) -> Cow<'_, Node> {
        self.made
            .bare
            .as_ref()
            .map_or_else(|| Cow::Owned(Node::new(&self.files, &[])), Cow::Borrowed)
    }

    /// The path and the file name of each file in lower case, in the order of the files: the ones
    /// made, or new ones.
    pub fn lower(&self) -> Cow<'_, [(String, String)]> {
        self.made
            .lower
            .as_deref()
            .map_or_else(|| Cow::Owned(lower(&self.files)), Cow::Borrowed)
    }
}

/// A folder: its folders by name and its files.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Node {
    dirs: BTreeMap<String, Node>,
    files: Vec<String>,
}

impl Node {
    /// The folder tree of `files` and `dirs`, each a path from the folder of the tree.
    pub fn new(files: &[PathBuf], dirs: &[PathBuf]) -> Node {
        let mut root = Node::default();
        for d in dirs {
            d.iter().fold(&mut root, |node, part| {
                node.dirs
                    .entry(part.to_string_lossy().into_owned())
                    .or_default()
            });
        }
        for f in files {
            let parts: Vec<String> = f.iter().map(|c| c.to_string_lossy().into_owned()).collect();
            // A path with no name is no file.
            let Some((name, dirs)) = parts.split_last() else {
                continue;
            };
            let node = dirs
                .iter()
                .fold(&mut root, |node, d| node.dirs.entry(d.clone()).or_default());
            node.files.push(name.clone());
        }
        root
    }

    /// The folder at `rel` from this one; None when it holds no file and no folder.
    pub fn at(&self, rel: &Path) -> Option<&Node> {
        rel.iter().try_fold(self, |node, part| {
            node.dirs.get(part.to_string_lossy().as_ref())
        })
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
            out.push(Row {
                rel: rel.clone(),
                name,
                depth,
                kind: Kind::Dir { open },
                section: false,
            });
            if open {
                child.flatten(opened, rel, depth + 1, out);
            }
        }
        out.extend(self.files.iter().map(|f| Row {
            rel: at.join(f),
            name: f.clone(),
            depth,
            kind: Kind::File,
            section: false,
        }));
    }
}

#[cfg(test)]
#[path = "listing_tests.rs"]
mod tests;
