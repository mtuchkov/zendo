//! The texts of the documents as the model knows them: what a write of zendo gave, and what a
//! job or the screen reads without the disk.
use super::Library;
use super::Out;
use super::msg::Asked;
use super::peek::Msg as Peek;
use crate::core::shared as core_shared;
use crate::core::shared::disk::Source;
use crate::core::shared::note::Note;
use crate::core::shared::{At, Ticket};
use crate::text::note_names;
use crate::text::shared as text_shared;
use crate::text::worktree;
use std::cmp::Reverse;
use std::path::{Path, PathBuf};

impl Library {
    /// The ticket of the load of the documents that waits for its answer.
    pub fn waiting_load(&self) -> Option<core_shared::Ticket> {
        self.notes.waiting()
    }

    /// The document `path` has the text `body` since `at`: zendo asked for its write. The open
    /// document stays. A note in a worktree is not in the notes of the store (FILES-49).
    pub(super) fn has_text(
        &mut self,
        path: PathBuf,
        body: &text_shared::Shared,
        at: chrono::DateTime<chrono::Local>,
    ) {
        if !self.loads_read(&path) && !self.extra.contains(&path) {
            self.extra.push(path.clone());
        }
        // The note of a save that the library has already, as after the write of the same save,
        // stays: its text is shared, and its hash is made once (BUDGET-1).
        if self.notes().iter().any(|n| {
            n.path == path && n.modified == at && text_shared::Shared::same(n.shared_body(), body)
        }) {
            return;
        }
        // The runtime makes the hash of the text, off the loop (`hash_asks`, BUDGET-1).
        self.keep_note(Note::unhashed(&path, body.clone(), at));
    }

    /// The texts of the library that wait for a hash that nobody asked for: they count as asked
    /// now. A text that several notes share is asked once.
    pub(super) fn hash_asks(&mut self) -> Vec<text_shared::Shared> {
        let mut asks: Vec<text_shared::Shared> = Vec::new();
        for note in self
            .notes
            .edit()
            .iter_mut()
            .filter(|n| n.text_hash().is_none())
        {
            if note.ask_hash()
                && !asks
                    .iter()
                    .any(|a| text_shared::Shared::same(a, note.shared_body()))
            {
                asks.push(note.shared_body().clone());
            }
        }
        asks
    }

    /// The runtime made the hash `hash` of the text `body`: each note that holds that text takes it.
    pub(super) fn hashed(&mut self, body: &text_shared::Shared, hash: &str) {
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
        notes.sort_by_key(|n| Reverse(n.modified));
        self.notes_changed();
    }

    /// The editor saved the document `path` with the text `body`: it is the open document.
    pub(super) fn saved(
        &mut self,
        path: PathBuf,
        body: &text_shared::Shared,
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

    /// What the load `ticket` saw, when it is the newest one: a file that it read or found busy is
    /// there, a file that it names as gone is not, and a file that it could not look at is in
    /// neither (S76-17, S76-22, S76-28). An older load tells nothing.
    pub(super) fn saw(
        &self,
        ticket: Ticket,
        (notes, gone, busy): (&[Note], &[PathBuf], &[PathBuf]),
    ) -> Option<Out> {
        let there = notes.iter().map(|note| note.path.clone());
        let there = there.chain(busy.iter().cloned()).collect();
        (self.waiting_load() == Some(ticket)).then(|| Out::Saw {
            there,
            gone: gone.to_vec(),
        })
    }

    /// What a save goes on: the note that the library has under the first of `names` that it
    /// knows, while its load waits (WRITE-13, WRITE-31, S76-27).
    pub(super) fn save_base(&self, names: &[PathBuf]) -> Out {
        let known = names
            .iter()
            .find_map(|name| self.notes().iter().find(|note| note.path == *name));
        Out::SaveBase {
            known: known.cloned(),
            waiting: self.waiting_load(),
        }
    }

    /// The whole text of the document `path`, as `body_of`, shared with no copy (BUDGET-1).
    pub fn shared_body_of(&self, path: &Path) -> Option<&text_shared::Shared> {
        self.notes()
            .iter()
            .find(|n| n.path == path)
            .map(|n| n.shared_body())
    }

    /// The open document as a path from the root of the repository, without its worktree: the
    /// path of its other versions (FILES-45, FILES-48). None outside the repository, also for a path
    /// that leaves it through `..`.
    pub(super) fn peek_doc(&self) -> Option<String> {
        worktree::doc_rel(&self.store.root, self.current.as_ref()?)
    }

    /// The note of the other version `other` of the document `doc` with the text `body`, read at
    /// `at`, while the key of `other` is held; its title is the one of its text, else its path.
    pub(super) fn other_version(
        &self,
        other: core_shared::Other,
        read: Option<(String, String)>,
        at: chrono::DateTime<chrono::Local>,
    ) -> Option<Note> {
        let (doc, body) = read.filter(|_| self.peek.on() == Some(other))?;
        let title = note_names::title_of(&body).unwrap_or_else(|| doc.clone());
        let path = self.store.root.join(&doc);
        Some(Note::new(path, title, None, at, body))
    }

    /// The key of the other version `other` is held: while a document of the repository is open,
    /// the read of that version from the root goes to the runtime (FILES-45, FILES-48).
    pub(super) fn peek_hold(&mut self, other: core_shared::Other, now: At) -> Vec<Out> {
        let doc = self.peek_doc();
        let hold = Peek::Hold {
            other,
            doc: doc.is_some(),
        };
        let root = self.store.root.clone();
        let source = |doc: String| match other {
            core_shared::Other::Disk => Source::File(root.join(&doc)),
            core_shared::Other::Main => Source::Main { root, doc },
        };
        let source = doc.map(source);
        let read = |ticket| {
            source.map(|source| Out::Peek {
                other,
                ticket,
                source,
            })
        };
        self.peek_said(hold, now, read)
    }

    /// A message of the held key: the read of the other version that it starts (`read` makes its
    /// out), and the read that it makes old, which the parent cancels (TICKET-6).
    pub(super) fn peek_said(
        &mut self,
        msg: Peek,
        now: At,
        read: impl FnOnce(Ticket) -> Option<Out>,
    ) -> Vec<Out> {
        let (asked, cancel, ended) = self.peek.update(msg, now.instant);
        let ended = ended.then_some(Out::PeekEnded);
        let cancel = cancel.map(|ticket| Out::Cancel(Asked::Peek, ticket));
        asked
            .and_then(read)
            .into_iter()
            .chain(cancel)
            .chain(ended)
            .collect()
    }
}
