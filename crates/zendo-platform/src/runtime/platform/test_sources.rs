//! The sources of the tests of the platform: outlets into one queue of the test, and a look at the
//! disk and a scan of the tree without git, so that a test of the sources names neither the core
//! nor a pillar (PILLAR-18, ADR 0049).
use super::outlet::Outlet;
use super::sources::{Knows, Own, Sinks, Sources, Start};
use super::tree_walk::{Walk, Walked};
use crate::core::shared::disk::{Look, Seen};
use crate::core::shared::tree::{Made, Scan, Scanned};
use crate::core::shared::watches::{WatchFailed, WatchStop};
use crate::core::shared::{library_io, tree_io};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;
use std::{fs, iter};
use tokio::sync::mpsc::UnboundedSender;

/// What a source told the test.
#[derive(Debug)]
pub(crate) enum Got {
    /// A fact of the disk.
    Disk(library_io::News),
    /// A watch failed.
    Failed(WatchFailed),
    /// A fact of the tree.
    Tree(tree_io::News),
    /// The watch of the tree stopped at its limit.
    Limit(WatchStop),
}

/// An outlet into the queue of the test: each answer as what the source told.
struct Ear<T> {
    queue: UnboundedSender<Got>,
    got: fn(T) -> Got,
}

impl<T> Outlet<T> for Ear<T> {
    fn send(&self, answer: T) -> bool {
        self.queue.send((self.got)(answer)).is_ok()
    }

    fn is_closed(&self) -> bool {
        self.queue.is_closed()
    }
}

/// The outlet of `got` into `queue`.
pub(crate) fn ear<T: 'static>(
    queue: &UnboundedSender<Got>,
    got: fn(T) -> Got,
) -> Arc<dyn Outlet<T>> {
    Arc::new(Ear {
        queue: queue.clone(),
        got,
    })
}

/// The outlets of the source of the tree into `queue`.
pub(crate) fn tree_sinks(queue: &UnboundedSender<Got>) -> super::tree_watch::Sinks {
    super::tree_watch::Sinks {
        tree: ear(queue, Got::Tree),
        limit: ear(queue, Got::Limit),
        failed: ear(queue, Got::Failed),
    }
}

/// The sources of a test, which tell into `queue`; the subscriptions are what the sources of the
/// platform follow.
pub(crate) fn sources(queue: &UnboundedSender<Got>) -> Sources<Own> {
    let sinks = Sinks {
        seen: ear(queue, Got::Disk),
        failed: ear(queue, Got::Failed),
        tree: tree_sinks(queue),
    };
    Sources::new(sinks, Box::new(NoPillars), |own| Some(own.clone()), KNOWS)
}

/// A test has no source of a pillar.
struct NoPillars;

impl Start<Own> for NoPillars {
    fn sync(&mut self, _: &[Own]) {}
}

/// What the sources of a test ask of the documents: a look that counts the notes, and a scan that
/// walks the folder of the view without git.
pub(crate) const KNOWS: Knows = Knows {
    look,
    scan,
    notes: |scan| scan.notes.as_deref().map(notes).unwrap_or_default(),
    notes_folders: |scan| scan.notes.as_deref().map(folders).unwrap_or_default(),
    named: |_| Vec::new(),
};

/// The folders that are not hidden under `dir`, with `dir`.
fn folders(dir: &Path) -> Vec<PathBuf> {
    let under = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
        .flat_map(|e| folders(&e.path()));
    iter::once(dir.to_path_buf()).chain(under).collect()
}

/// The markdown files under the notes folder `dir`, relative to it, in order.
fn notes(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = folders(dir)
        .iter()
        .flat_map(|folder| fs::read_dir(folder).into_iter().flatten().flatten())
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "md"))
        .filter_map(|p| p.strip_prefix(dir).ok().map(Path::to_path_buf))
        .collect();
    files.sort();
    files
}

/// A look of a test: the notes of the folder and the newest change of a note or of the open
/// document, and the open document.
pub(crate) fn look(look: &Look) -> Seen {
    let modified = |path: &Path| fs::metadata(path).and_then(|m| m.modified()).ok();
    let notes: Vec<Option<SystemTime>> = fs::read_dir(&look.notes)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
        .map(|e| e.metadata().and_then(|m| m.modified()).ok())
        .collect();
    let open = look.open.as_deref().and_then(modified);
    Seen {
        notes: (
            notes.len(),
            notes.iter().copied().chain([open]).max().flatten(),
        ),
        open: look.open.clone().map(|path| (path.clone(), path.exists())),
        number: look.number,
        ..Seen::default()
    }
}

/// A scan of a test: the walk of the folder of the view, with no notes and no git.
fn scan(scan: Scan, _: bool) -> (Scanned, Option<(Walk, Walked)>) {
    let walk = Walk::of(&scan);
    let walked = walk.as_ref().map(Walk::all);
    let (files, dirs) = match (&walk, &walked) {
        (Some(walk), Some(walked)) => (walked.files.clone(), walk.dirs(walked)),
        _ => (Vec::new(), Vec::new()),
    };
    let found = Scanned {
        notes_files: Vec::new(),
        named_files: Vec::new(),
        files,
        dirs,
        changes: None,
        made: Made::default(),
        against: None,
        main_from_origin: false,
        scan,
    };
    (found, walk.zip(walked))
}
