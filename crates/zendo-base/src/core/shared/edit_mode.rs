//! The plain data of the writer of the documents that the root and the screen name (COMP-2,
//! VIEW-1): its mode, and the mark of `say here` in a note. The editors of the docs group decide; no
//! model lives here.
use std::path::PathBuf;

/// What the screen shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Read,
    Write,
}

/// The mark of `ctrl-shift-s`: where the arrow is, and the thread that answers.
#[derive(Clone, Debug)]
pub struct Say {
    pub path: PathBuf,
    /// The source line and char of the mark: the arrow shows left of its row.
    pub line: usize,
    pub col: usize,
    pub key: String,
    pub rewrite: bool,
}
