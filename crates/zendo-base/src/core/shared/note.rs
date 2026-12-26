//! Notes are plain markdown files in one folder of the repo, and the files of the code that the
//! find panel and the editor show the same way. The first `# ` line is the title. The file name
//! starts with the date. The runtime reads the files (`docs::notes`); this module is the data.
use crate::text::note_names::{name_of, strip_date, tags_in};
use crate::text::shared;
use chrono::{DateTime, Local, NaiveDate};
use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use sums::TextHash;
pub use sums::{Facts, TextKey};

mod sums;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    pub path: PathBuf,
    pub title: String,
    pub created: Option<NaiveDate>,
    pub modified: DateTime<Local>,
    /// The text: read only, so that the hash made of it stays the hash of it. The writes and the
    /// loglet of a save share it (BUDGET-1).
    body: shared::Shared,
    /// The hash of `body`: made with a note that the runtime reads, and by the runtime for a text
    /// of the model (`sums.rs`). A new text comes in a new note, so a draw of the note reads no
    /// text (BUDGET-1), and the note holds no cell that a draw fills (MODEL-3, B4D-4).
    hash: TextHash,
    /// The lines of `body`, counted once: the view of a code file reads it on each draw (BUDGET-1).
    lines: usize,
}

impl Note {
    /// The notes `notes` in the order of the library: the one changed last first.
    pub fn newest_first(notes: &mut [Note]) {
        notes.sort_by_key(|note| Reverse(note.modified));
    }

    /// The note `path` with the title `title` and the text `body`, with no read of the file.
    pub fn new(
        path: PathBuf,
        title: String,
        created: Option<NaiveDate>,
        modified: DateTime<Local>,
        body: impl Into<shared::Shared>,
    ) -> Note {
        Note::made(path, title, created, modified, body.into()).hashed_now()
    }

    /// The note of the file `path` with the text `body`, changed last at `modified`: no read.
    pub fn of(path: &Path, body: impl Into<shared::Shared>, modified: DateTime<Local>) -> Note {
        Note::unhashed(path, body.into(), modified).hashed_now()
    }

    /// The note of `of` with no hash of its text yet: the runtime makes it (`sums.rs`).
    pub fn unhashed(path: &Path, body: shared::Shared, modified: DateTime<Local>) -> Note {
        let (title, created) = name_of(path, &body);
        Note::made(path.to_path_buf(), title, created, modified, body)
    }

    /// The lines of the text, as `body().lines().count()`, with no read of the text.
    pub fn line_count(&self) -> usize {
        self.lines
    }

    /// The text of the note.
    pub fn body(&self) -> &str {
        &self.body
    }

    /// The text of the note, shared with no copy.
    pub fn shared_body(&self) -> &shared::Shared {
        &self.body
    }

    pub fn stem(&self) -> String {
        self.path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    /// The link name: the file stem without its date prefix.
    pub fn link_name(&self) -> String {
        strip_date(&self.stem()).to_string()
    }

    pub fn tags(&self) -> Vec<String> {
        tags_in(&self.body)
    }

    pub fn words(&self) -> usize {
        self.body.split_whitespace().count()
    }

    /// True when this note has a `[[name]]` link to `other`.
    pub fn links_to(&self, other: &Note) -> bool {
        let a = format!("[[{}]]", other.link_name());
        let b = format!("[[{}]]", other.stem());
        self.path != other.path && (self.body.contains(&a) || self.body.contains(&b))
    }
}

/// The folder of the notes of a repository, and the root that its paths are shown from. The
/// runtime reads it (`docs::notes`).
#[derive(Default)]
pub struct Store {
    pub root: PathBuf,
    pub dir: PathBuf,
}

impl Store {
    pub fn new(root: PathBuf, dir: PathBuf) -> Self {
        Self { root, dir }
    }

    pub fn rel<'a>(&self, path: &'a Path) -> &'a Path {
        path.strip_prefix(&self.root).unwrap_or(path)
    }
}

#[cfg(test)]
#[path = "note_tests.rs"]
mod tests;
