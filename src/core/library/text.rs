//! The texts of the documents as the model knows them: what a write of zendo gave, and what a
//! job or the screen reads without the disk.
use super::Library;
use crate::docs::notes::Note;
use std::path::{Path, PathBuf};

impl Library {
    /// The ticket of the load of the documents that waits for its answer.
    pub fn waiting_load(&self) -> Option<crate::core::shared::Ticket> {
        self.notes.waiting()
    }

    /// The document `path` has the text `body` since `at`: zendo asked for its write. The open
    /// document stays. A note in a worktree is not in the notes of the store (FILES-49).
    pub(super) fn has_text(
        &mut self,
        path: PathBuf,
        body: &crate::text::shared::Shared,
        at: chrono::DateTime<chrono::Local>,
    ) {
        if !self.loads_read(&path) && !self.extra.contains(&path) {
            self.extra.push(path.clone());
        }
        // The note of a save that the library has already, as after the write of the same save,
        // stays: its text is shared, and its hash is made once (BUDGET-1).
        if self.notes().iter().any(|n| {
            n.path == path
                && n.modified == at
                && crate::text::shared::Shared::same(n.shared_body(), body)
        }) {
            return;
        }
        // The runtime makes the hash of the text, off the loop (`hash_asks`, BUDGET-1).
        self.keep_note(Note::unhashed(&path, body.clone(), at));
    }

    /// The texts of the library that wait for a hash that nobody asked for: they count as asked
    /// now. A text that several notes share is asked once.
    pub(super) fn hash_asks(&mut self) -> Vec<crate::text::shared::Shared> {
        let mut asks: Vec<crate::text::shared::Shared> = Vec::new();
        for note in self
            .notes
            .edit()
            .iter_mut()
            .filter(|n| n.text_hash().is_none())
        {
            if note.ask_hash()
                && !asks
                    .iter()
                    .any(|a| crate::text::shared::Shared::same(a, note.shared_body()))
            {
                asks.push(note.shared_body().clone());
            }
        }
        asks
    }

    /// The runtime made the hash `hash` of the text `body`: each note that holds that text takes it.
    pub(super) fn hashed(&mut self, body: &crate::text::shared::Shared, hash: &str) {
        self.notes
            .edit()
            .iter_mut()
            .for_each(|n| n.take_hash(body, hash));
    }

    /// The library has `note` in the place of the one of its path.
    pub(super) fn keep_note(&mut self, note: Note) {
        let notes = self.notes.edit();
        match notes.iter_mut().find(|n| n.path == note.path) {
            Some(known) => *known = note,
            None => notes.push(note),
        }
        notes.sort_by_key(|n| std::cmp::Reverse(n.modified));
        self.notes_changed();
    }

    /// The editor saved the document `path` with the text `body`: it is the open document.
    pub(super) fn saved(
        &mut self,
        path: PathBuf,
        body: &crate::text::shared::Shared,
        at: chrono::DateTime<chrono::Local>,
    ) {
        self.has_text(path.clone(), body, at);
        self.as_is = self.as_is.take().filter(|p| *p == path);
        self.current = Some(path);
        self.drop_open();
    }

    /// The text of the document `path` as the model knows its file, without the new lines at
    /// its end; none: the model knows no file.
    pub fn text_of(&self, path: &Path) -> Option<String> {
        self.body_of(path)
            .map(|body| body.trim_end_matches('\n').to_string())
    }

    /// The whole text of the document `path` as the model knows its file: a note, or a file that
    /// was open in this run.
    pub fn body_of(&self, path: &Path) -> Option<&str> {
        self.shared_body_of(path).map(|body| &**body)
    }

    /// The document that the user chose: the one that opens, else the open one (DOC-12).
    pub fn chosen(&self) -> Option<&PathBuf> {
        self.opening().or(self.current.as_ref())
    }

    /// `path` is the open document, and no other one opens (DOC-12).
    pub fn shows(&self, path: &Path) -> bool {
        self.current.as_deref() == Some(path) && self.opening.is_none()
    }

    /// The open document when it is a document of the library: a load reads it whatever its size
    /// (A6W-91).
    pub fn open_note(&self) -> Option<PathBuf> {
        let known = |path: &&PathBuf| self.notes().iter().any(|note| &note.path == *path);
        self.current.as_ref().filter(known).cloned()
    }

    /// The whole text of the document `path`, as `body_of`, shared with no copy (BUDGET-1).
    pub fn shared_body_of(&self, path: &Path) -> Option<&crate::text::shared::Shared> {
        self.notes()
            .iter()
            .find(|n| n.path == path)
            .map(|n| n.shared_body())
    }

    /// The note of the other version `other` of the document `doc` with the text `body`, read at
    /// `at`, while the key of `other` is held; its title is the one of its text, else its path.
    pub(super) fn other_version(
        &self,
        other: crate::core::shared::Other,
        read: Option<(String, String)>,
        at: chrono::DateTime<chrono::Local>,
    ) -> Option<crate::docs::notes::Note> {
        let (doc, body) = read.filter(|_| self.peek.on() == Some(other))?;
        let title = crate::docs::notes::title_of(&body).unwrap_or_else(|| doc.clone());
        let path = self.store.root.join(&doc);
        Some(crate::docs::notes::Note::new(path, title, None, at, body))
    }
}
