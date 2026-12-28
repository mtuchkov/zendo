//! Where the files that the commands name are: the new notes that got another name than the core
//! asked for, and the files and the folders that moved (NOTE-35, FILES-13).
use crate::core::app::FileOp;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The steps from the names of the core to the names of the files, each with its number and the
/// name that the core asked it under: a step is for the commands that named its name before it, so
/// a name follows on only to a later step (S76-32). A step is under the name that the file left,
/// so that a name that an earlier step took there goes on from it (B4B-190).
#[derive(Debug, Default)]
pub(in crate::runtime) struct Placed {
    steps: HashMap<PathBuf, (u64, PathBuf, PathBuf)>,
    made: u64,
}

impl Placed {
    /// The file of `from` is `to` now.
    pub(in crate::runtime) fn insert(&mut self, from: PathBuf, to: PathBuf) {
        self.moved(from.clone(), from, to);
    }

    /// The file that the core asked to move as `asked` left the name `from` for `to`.
    pub(in crate::runtime) fn moved(&mut self, asked: PathBuf, from: PathBuf, to: PathBuf) {
        self.made += 1;
        self.steps.insert(from, (self.made, to, asked));
    }

    /// The core follows the file of `from`: its step goes, under the name that the file left or the
    /// name that the core asked under.
    pub(in crate::runtime) fn remove(&mut self, from: &Path) {
        self.steps
            .retain(|left, (_, _, asked)| left != from && asked != from);
    }

    /// Where `path` is: its step, and each later step from there on, also the move of a folder
    /// that holds it (B4B-171). A step from another file into the name is later than the steps of
    /// that name, so it does not lead on to them.
    pub(in crate::runtime) fn real(&self, path: PathBuf) -> PathBuf {
        self.follow(path, true)
    }

    /// Where a name that the core gives a file that is not there yet is: inside the new name of
    /// each folder of it that moved, but not where a file of the same name went (B4B-190).
    pub(in crate::runtime) fn inside(&self, path: PathBuf) -> PathBuf {
        self.follow(path, false)
    }

    /// The operation on the files as they are: a note that got a different name is under that
    /// name, and a name inside a folder that moved before is inside its new name, also the target
    /// of a move (B4B-190).
    pub(in crate::runtime) fn op(&self, op: FileOp) -> FileOp {
        match op {
            FileOp::Delete { path, trash } => FileOp::Delete {
                path: self.real(path),
                trash,
            },
            FileOp::DeleteFolder { path, trash } => FileOp::DeleteFolder {
                path: self.real(path),
                trash,
            },
            FileOp::DeleteAll {
                path,
                count,
                trash,
                unsaved,
            } => FileOp::DeleteAll {
                path: self.real(path),
                count,
                trash,
                unsaved,
            },
            FileOp::Restore { trashed, path } => FileOp::Restore {
                trashed,
                path: self.inside(path),
            },
            FileOp::Unmake { path, body } => FileOp::Unmake {
                path: self.real(path),
                body,
            },
            FileOp::UnmakeFolder { path } => FileOp::UnmakeFolder {
                path: self.real(path),
            },
            FileOp::Move { old, target, done } => FileOp::Move {
                old: self.real(old),
                target: self.inside(target),
                done,
            },
            FileOp::Make {
                path,
                title,
                template,
            } => FileOp::Make {
                path: self.inside(path),
                title,
                template,
            },
            FileOp::MakeFolder { path } => FileOp::MakeFolder {
                path: self.inside(path),
            },
        }
    }

    /// `path` through the steps of its folders, and with `whole` the steps of itself too.
    fn follow(&self, mut path: PathBuf, whole: bool) -> PathBuf {
        let mut after = 0;
        let holds = |from: &Path, path: &Path| path.starts_with(from) && (whole || from != path);
        while let Some((from, (made, to, _))) = self
            .steps
            .iter()
            .filter(|(from, (made, ..))| *made > after && holds(from, &path))
            .min_by_key(|(_, (made, ..))| *made)
        {
            let rest = path
                .strip_prefix(from)
                .unwrap_or(Path::new(""))
                .to_path_buf();
            (path, after) = (
                if rest.as_os_str().is_empty() {
                    to.clone()
                } else {
                    to.join(rest)
                },
                *made,
            );
        }
        path
    }
}
