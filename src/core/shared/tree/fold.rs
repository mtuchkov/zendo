//! Folding: one folder or main material, all of them, and the folders above a file. Every folder
//! and main material starts closed (FILES-56).
use super::{BTreeSet, Path, PathBuf, Tree, section_id};
use std::ops::Deref;

impl Tree {
    /// Open every folder on the way to `rel` and select it.
    pub fn reveal(&mut self, rel: &Path) {
        // In the structure view, open the most specific main material that holds the file.
        if let Some(p) = self.section_of(rel) {
            self.opened.insert(p);
        }
        self.opened.extend(folders_above(rel));
        if let Some(i) = self.rows().iter().position(|r| r.rel == rel) {
            self.sel = i;
        }
        self.reveal_later(rel);
    }

    /// Open or close a folder or a main material (FILES-5).
    pub fn toggle(&mut self, rel: &Path) {
        if !self.opened.remove(rel) {
            self.opened.insert(rel.to_path_buf());
        }
    }

    /// `[+]` in the head of the tree: every folder and main material opens (FILES-57).
    pub fn expand_all(&mut self) {
        let mut open: Vec<PathBuf> = self
            .listing
            .files()
            .iter()
            .flat_map(|f| folders_above(f))
            .collect();
        open.extend(self.listing.dirs().iter().cloned());
        open.extend(self.structure.iter().flat_map(|s| s.main().map(section_id)));
        if let Some(d) = &self.notes {
            open.push(d.clone());
            open.extend(self.notes_files.iter().flat_map(|f| {
                folders_above(&d.join(f))
                    .filter(|p| p.starts_with(d))
                    .collect::<Vec<_>>()
            }));
        }
        self.opened.extend(open);
    }

    /// `[-]` in the head of the tree: every folder and main material closes, and the selection goes
    /// to the top (FILES-57).
    pub fn collapse_all(&mut self) {
        self.opened.clear();
        (self.sel, self.scroll) = (0, 0);
    }
}

/// The folders and main materials that are open, and the number of their changes: the rows of
/// the tree compare the number, not the folders (BUDGET-1). Its methods are the only ways to
/// change them.
#[derive(Debug, Default)]
pub struct Opened {
    set: BTreeSet<PathBuf>,
    rev: u64,
}

impl Deref for Opened {
    type Target = BTreeSet<PathBuf>;

    fn deref(&self) -> &BTreeSet<PathBuf> {
        &self.set
    }
}

impl Opened {
    pub fn insert(&mut self, folder: PathBuf) -> bool {
        let new = self.set.insert(folder);
        self.count(new)
    }

    pub fn remove(&mut self, folder: &Path) -> bool {
        let gone = self.set.remove(folder);
        self.count(gone)
    }

    pub fn extend(&mut self, folders: impl IntoIterator<Item = PathBuf>) {
        let before = self.set.len();
        self.set.extend(folders);
        self.count(self.set.len() != before);
    }

    pub fn clear(&mut self) {
        let any = !self.set.is_empty();
        self.set.clear();
        self.count(any);
    }

    /// A change counts only when the set changed: a reveal of an open folder makes no new rows.
    fn count(&mut self, changed: bool) -> bool {
        self.rev += u64::from(changed);
        changed
    }

    /// The number of changes.
    pub fn rev(&self) -> u64 {
        self.rev
    }
}

/// The folders that hold `rel`, from its parent up; without the root.
fn folders_above(rel: &Path) -> impl Iterator<Item = PathBuf> + '_ {
    rel.ancestors()
        .skip(1)
        .filter(|d| !d.as_os_str().is_empty())
        .map(Path::to_path_buf)
}
