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
#[derive(Clone, Debug)]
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
