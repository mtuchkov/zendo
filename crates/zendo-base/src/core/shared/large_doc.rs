//! The plain data of the large documents that their parent and the root name (COMP-2, COMP-5):
//! the moves of the read view, the edits and the steps of write mode, the part of a document that
//! a cancel names, and the backup that a save met. The large documents hold no model here.
use crate::core::shared::BaseHash;
use crate::text::windows::Kind;
use std::path::PathBuf;

/// A move of the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// The cursor `by` lines down, up when negative; the view follows it.
    Lines(isize),
    /// A turn of the wheel: the view and the cursor `n` lines.
    Wheel {
        up: bool,
        n: usize,
    },
    /// The first line; the last line, in the view of the last lines.
    Home,
    End,
    /// The cursor on the line `row`, the view from the line `top`, else with the cursor
    /// `JUMP_LEAD` lines under its top, as a jump of the reader: the place of an open (A6W-92).
    To {
        top: Option<usize>,
        row: usize,
    },
}

/// What a key does in write mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    Type(char),
    Newline,
    Backspace,
    Delete,
    Left,
    Right,
    Home,
    End,
    Undo,
    Redo,
}

/// A step of write mode on a large document (DOC-32).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Start,
    /// Write mode of a tab that comes back starts with the cursor at the char `0` of its line, now
    /// or once a scan ends (TABS-25).
    Resume(usize),
    /// Write mode ends; the edits stay until their save ends.
    Stop,
    Edit(Edit),
    Save,
    /// The edits that cannot be saved go (A6W-102).
    Drop,
    /// The user was told that a second esc or quit drops the edits that are not saved.
    Warn,
    /// Esc: the edits go to the save and write mode ends; edits that cannot be saved stay once,
    /// with the words that say so, and a second esc drops them (A6W-102).
    Done,
}

/// The request of a document whose task a cancel names: the scan, the read of a window kind, or
/// the read ahead of the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Index,
    Head,
    Tail,
    Place,
    Ahead,
    /// The save of the edits (DOC-31).
    Save,
}

/// The part of a read of the window kind `kind`.
impl From<Kind> for Part {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Head => Part::Head,
            Kind::Tail => Part::Tail,
            Kind::Place => Part::Place,
        }
    }
}

/// A backup that stops a save, without the text of the two files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub path: PathBuf,
    pub backup: PathBuf,
    /// The file; none when it is not there.
    pub file: Option<Sized>,
    /// The backup; none when it does not read as a file.
    pub kept: Option<Sized>,
}

/// One of the two files of a backup that waits: its bytes, and the hash of its bytes, the hash that
/// a choice of the user names (`conflicts::Cmd::Choose`, WRITE-29).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sized {
    pub len: u64,
    pub hash: BaseHash,
}
