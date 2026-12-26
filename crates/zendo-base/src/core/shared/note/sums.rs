//! The hash and the lines of the text of a note. A note that the runtime reads gets its hash at
//! once; a note of a text of the model, as a save gives it, waits for the hash that the runtime
//! makes off the loop, so a save hashes no byte of the note on the loop (BUDGET-1).
use super::Note;
use crate::text::note_hash::{hash_text, lines_of};
use crate::text::note_names::name_of;
use crate::text::shared::Shared;
use chrono::{DateTime, Local, NaiveDate};
use std::path::{Path, PathBuf};

/// The hash of the text of a note, or why there is none yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TextHash {
    Made(String),
    /// Nobody asked the runtime for the hash yet.
    Wanted,
    /// The runtime makes the hash.
    Asked,
}

impl Note {
    /// The note with no hash of its text yet: its lines as its text counted them, when it did.
    pub(super) fn made(
        path: PathBuf,
        title: String,
        created: Option<NaiveDate>,
        modified: DateTime<Local>,
        body: Shared,
    ) -> Note {
        let lines = body.lines().unwrap_or_else(|| lines_of(&body));
        Note {
            path,
            title,
            created,
            modified,
            body,
            hash: TextHash::Wanted,
            lines,
        }
    }

    /// The note with the hash of its text, made now.
    pub(super) fn hashed_now(mut self) -> Note {
        self.hash = TextHash::Made(hash_text(&self.body));
        self
    }

    /// What the screen reads of the note, as plain data.
    pub fn facts(&self) -> Facts<'_> {
        let key = match self.text_hash() {
            Some(hash) => TextKey::Hash(hash),
            None => TextKey::Place(
                &self.path,
                self.modified,
                self.shared_body().place(),
                self.body().len(),
            ),
        };
        Facts {
            path: &self.path,
            title: &self.title,
            body: self.body(),
            created: self.created,
            modified: self.modified,
            hash: self.text_hash(),
            lines: self.line_count(),
            key,
        }
    }

    /// The hash of the text, as the recap keeps it of the text that it read; none while the runtime
    /// makes it.
    pub fn text_hash(&self) -> Option<&str> {
        match &self.hash {
            TextHash::Made(hash) => Some(hash),
            TextHash::Wanted | TextHash::Asked => None,
        }
    }

    /// The text waits for a hash that nobody asked for: it counts as asked now. True when it did.
    pub fn ask_hash(&mut self) -> bool {
        let wanted = matches!(self.hash, TextHash::Wanted);
        if wanted {
            self.hash = TextHash::Asked;
        }
        wanted
    }

    /// The runtime made the hash `hash` of the text `body`: the note takes it while it holds that
    /// text.
    pub fn take_hash(&mut self, body: &Shared, hash: &str) {
        if Shared::same(&self.body, body) {
            self.hash = TextHash::Made(hash.to_string());
        }
    }

    /// The note under the path `to`: the text, its hash and its lines stay, with no read of the
    /// text; the title and the date come from the new name.
    pub fn renamed(&self, to: &Path) -> Note {
        let (title, created) = name_of(to, &self.body);
        Note {
            path: to.to_path_buf(),
            title,
            created,
            modified: self.modified,
            body: self.body.clone(),
            hash: self.hash.clone(),
            lines: self.lines,
        }
    }
}

/// What names the text of a note while it lives: its hash; while the runtime makes the hash, the
/// path and the time of the note with the place of the text and its length (BUDGET-1).
#[derive(Hash)]
pub enum TextKey<'a> {
    Hash(&'a str),
    Place(&'a Path, DateTime<Local>, usize, usize),
}

/// The facts of a note that the screen and the root read: plain data, no reference to the note.
pub struct Facts<'a> {
    pub path: &'a Path,
    pub title: &'a str,
    pub body: &'a str,
    pub created: Option<NaiveDate>,
    pub modified: DateTime<Local>,
    /// The hash of the text, none while the runtime makes it.
    pub hash: Option<&'a str>,
    /// The number of lines of the text.
    pub lines: usize,
    /// What names the text while it lives.
    pub key: TextKey<'a>,
}
