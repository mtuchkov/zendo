//! The plain data of a file that has a backup `name~~` (WRITE-18 to WRITE-29): what each of the two
//! files holds, the side that the user keeps, what the runtime found at the file or did with it,
//! and the kind of a row of the list of the lost changes that the screen draws, with the window of
//! that list (S77-1, S77-2), which the backups and the screen both count.
//! The backups of the docs group decide; the runtime reads and changes the files. No model lives
//! here.
use crate::core::shared::BaseHash;

/// One row of the list of the changes: the line of a change, a line that is lost, a line of the
/// file in its place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LostRow {
    At,
    Lost,
    File,
}

/// One of the two versions of a file that has a backup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    File,
    Backup,
}

/// What one of the two files holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Version {
    Missing,
    Text(String),
    /// Bytes that are not UTF-8 text: no valid content (WRITE-27).
    Bytes(BaseHash),
    /// A file larger than the budget of the windows of a document: its bytes and their hash, and
    /// not its text, which the core does not hold (DOC-27, A6W-110).
    Large {
        len: u64,
        hash: BaseHash,
    },
}

impl Version {
    pub fn of(bytes: Option<Vec<u8>>) -> Self {
        match bytes.map(String::from_utf8) {
            None => Version::Missing,
            Some(Ok(text)) => Version::Text(text),
            Some(Err(e)) => Version::Bytes(BaseHash::of_bytes(e.as_bytes())),
        }
    }

    /// The hash of the bytes; none for a file that is not there.
    pub fn hash(&self) -> Option<BaseHash> {
        match self {
            Version::Missing => None,
            Version::Text(text) => Some(BaseHash::of(text)),
            Version::Bytes(hash) | Version::Large { hash, .. } => Some(hash.clone()),
        }
    }

    /// Whether the version holds valid content: a text, or a large text that the core does not
    /// hold (WRITE-27).
    pub fn valid(&self) -> bool {
        matches!(self, Version::Text(_) | Version::Large { .. })
    }

    pub fn text(&self) -> Option<&str> {
        if let Version::Text(text) = self {
            Some(text)
        } else {
            None
        }
    }
}

/// The file and its backup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Versions {
    pub file: Version,
    pub backup: Version,
}

impl Versions {
    pub fn of(&self, side: Side) -> &Version {
        if side == Side::File {
            &self.file
        } else {
            &self.backup
        }
    }
}

/// What the runtime found at a file, or did with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// No backup is there.
    None,
    /// A second zendo holds the lock of the file: its own write runs.
    Busy,
    Both(Versions),
    /// The choice is on the disk: the file holds the version of the side, and the backup is gone.
    Chosen(Side),
    Failed(String),
}

/// What the question of a backup that waits shows on the screen (VIEW-1): the name of its file,
/// its words, the list of the changes that the file loses with the first row that shows, what the
/// agent says about them, and whether its button asks (WRITE-18 to WRITE-20). It is empty while no
/// question shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestionView {
    pub shows: bool,
    pub name: String,
    pub words: String,
    pub rows: Vec<(LostRow, String)>,
    pub scroll: usize,
    pub explanation: Option<String>,
    pub can_explain: bool,
}

/// The part of a list that shows in its rows: the first row and the number of rows that show,
/// and whether a row of more shows above them and below them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    pub start: usize,
    pub len: usize,
    pub above: bool,
    pub below: bool,
}

/// The part of a list of `n` rows that shows in `room` rows from the scroll `scroll` (S77-2): the
/// rows of more take rows of their own, and a row of the list shows in each room of a row or more.
pub fn window(n: usize, room: usize, scroll: usize) -> Window {
    if n <= room {
        return Window {
            start: 0,
            len: n,
            above: false,
            below: false,
        };
    }
    let start = scroll.min(last_scroll(n, room));
    let above = start > 0 && room >= 2;
    let rest = room - usize::from(above);
    let below = start + rest < n && rest >= 2;
    Window {
        start,
        len: rest - usize::from(below),
        above,
        below,
    }
}

/// The last scroll of a list of `n` rows in `room` rows: its last row shows, under the row of
/// more above (S77-1).
pub fn last_scroll(n: usize, room: usize) -> usize {
    if n <= room {
        0
    } else {
        n - room.saturating_sub(1).max(1)
    }
}

#[cfg(test)]
#[path = "backup_tests.rs"]
mod tests;
