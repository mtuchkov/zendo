//! The moves that the core asked for and the runtime has not answered (S76-26, S76-27, S76-33):
//! the library has the text under the new name, the editors and the writes under the old one.
use std::path::{Path, PathBuf};

/// How the docs group follows a move of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follow {
    /// The file moved: the editors and the writes follow now.
    Now,
    /// The core asked for the move: the editors and the writes follow at its answer.
    Asked,
    /// The runtime refused a move that the core asked for, and the model takes it back.
    Back,
}

/// The waiting moves, in the order of their asks: each ends at its answer, done or refused.
#[derive(Default)]
pub(super) struct Moves(Vec<(PathBuf, PathBuf)>);

impl Moves {
    /// The core asked for the move of `old` to `new`.
    pub(super) fn asked(&mut self, old: &Path, new: &Path) {
        self.0.push((old.to_path_buf(), new.to_path_buf()));
    }

    /// The runtime answered the move of `old` to `target`, done or refused: it waits no more.
    pub(super) fn answered(&mut self, old: &Path, target: &Path) {
        if let Some(at) = self.0.iter().position(|(o, t)| o == old && t == target) {
            self.0.remove(at);
        }
    }

    /// A waiting move leaves the name `path`.
    pub(super) fn from(&self, path: &Path) -> bool {
        self.0.iter().any(|(old, _)| old == path)
    }

    /// The name where the waiting moves take the file of `path`, one after the other; none when
    /// they take it nowhere else.
    pub(super) fn to(&self, path: &Path) -> Option<PathBuf> {
        let at = self.0.iter().fold(path, |at, (old, new)| if old == at { new } else { at });
        (at != path).then(|| at.to_path_buf())
    }
}
