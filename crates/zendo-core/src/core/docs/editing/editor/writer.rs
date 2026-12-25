//! Write mode: the draft in the editor, the new note in a float, the mark of "say it here", and the
//! files that wait for a title or front matter (ADR 0008). The writer does not see the app.
use super::{Float, Mode, Reader, Say};
use crate::core::ui;
use crate::text::editor::Editor;
use crate::text::markdown;
use chrono::{DateTime, Local};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// A text in the editor and its file. The float and the screen behind it each have one.
pub struct Draft {
    editor: Editor,
    /// The file of the text; none before the first save of a new note.
    path: Option<PathBuf>,
    last_edit: Option<Instant>,
    saved_at: Option<DateTime<Local>>,
    /// The question before the undo of a change of another writer is open (UNDO-12).
    asks_external: bool,
    /// The hash of the lines of a held text, with the version that it is of: the key of the
    /// rows of read mode, made once for each text (BUDGET-1).
    hash: Option<(u64, u64)>,
}

impl Draft {
    /// An empty editor, as before write mode.
    fn empty() -> Self {
        Self {
            editor: document(""),
            path: None,
            last_edit: None,
            saved_at: None,
            asks_external: false,
            hash: None,
        }
    }

    /// A new note: an empty title line, the cursor on the first line of the body (FLOAT-17).
    pub fn new_note() -> Self {
        Self {
            editor: new_note_editor(),
            ..Self::empty()
        }
    }
}

/// The text of a new note: an empty title line, an empty line, and the cursor on the first line of
/// the body (FLOAT-17).
pub const NEW_NOTE: &str = "# \n\n";

fn new_note_editor() -> Editor {
    let mut editor = Editor::new(NEW_NOTE);
    // No file yet: the first save is the first operation of the loglet (UNDO-16).
    editor.as_document("");
    editor.move_to_end();
    editor
}

/// An editor of a document with the text of its file: its loglet takes only the saved text
/// (UNDO-16).
fn document(text: &str) -> Editor {
    let mut editor = Editor::new(text);
    editor.as_own_document();
    editor
}

pub struct Writer {
    /// The text of the note pane, its reader and its mode (ACTIVE-2).
    draft: Draft,
    reader: Reader,
    mode: Mode,
    /// `alt-n`: the new note in a float; the screen behind waits in it (FLOAT-1).
    float: Option<Float>,
    /// `ctrl-shift-s`: the arrow in the note, until the answer ends or `esc`.
    say: Option<Say>,
    /// The question that answers at the arrow (NOTE-27).
    say_asked: say::Asked,
    /// The document of the read view, with its geometry (DOC-2).
    document: Option<super::Document>,
    /// The floats opened so far: the number of the open one names its editor (VIEW-6).
    floats: u64,
    /// The ask of annotations of the document that waits (DOC-24).
    asks: notes::Asks,
}

impl Default for Writer {
    fn default() -> Self {
        Self {
            draft: Draft::empty(),
            reader: Reader::default(),
            mode: Mode::default(),
            float: None,
            say: None,
            say_asked: say::Asked::Not,
            document: None,
            floats: 0,
            asks: Default::default(),
        }
    }
}

impl Writer {
    pub fn editor(&self) -> &Editor {
        self.seen(Pass::Front).editor()
    }

    /// The editor, for the keys that edit the text.
    pub(in crate::core::docs::editing::editor) fn editor_mut(&mut self) -> &mut Editor {
        &mut self.active_mut().editor
    }

    /// The document that the note pane holds, with its editor: in read mode the open document,
    /// in write mode the one that the user writes (DOC-1).
    pub fn held(&self) -> Option<(&Path, &Editor)> {
        Some((self.draft.path.as_deref()?, &self.draft.editor))
    }

    /// Read mode: the note pane holds the document `path` with `text`. A new text goes on from
    /// the version before, with no selection and no history (DOC-1); the same text changes
    /// nothing, and write mode keeps the text of the user.
    pub(in crate::core::docs::editing::editor) fn hold(&mut self, text: &str, path: PathBuf) {
        if self.mode == Mode::Write {
            return;
        }
        let same_path = self.draft.path.as_deref() == Some(path.as_path());
        // The same text keeps its version, and the key of read mode with it: no line is hashed.
        if same_path
            && self
                .draft
                .editor
                .lines
                .iter()
                .map(String::as_str)
                .eq(text.split('\n'))
        {
            return;
        }
        let before = self.draft.editor.version();
        let editor = document(text).after(before);
        if same_path {
            self.reader
                .text_changed(&self.draft.editor.lines, &editor.lines);
        }
        let hash = Some((editor.version(), ui::stamp_lines(&editor.lines)));
        self.draft = Draft {
            editor,
            path: Some(path),
            hash,
            ..Draft::empty()
        };
    }

    /// The hash of the lines of the held text, while the text is the one that it was made of.
    pub fn held_hash(&self) -> Option<u64> {
        self.draft
            .hash
            .filter(|(version, _)| *version == self.draft.editor.version())
            .map(|(_, hash)| hash)
    }

    /// Read mode: the document `path` that the note pane holds has the new text `text`, from
    /// the library or from a write of zendo (UNDO-6: no operation of the history).
    pub(in crate::core::docs::editing::editor) fn rebase(&mut self, text: &str, path: &Path) {
        if self.draft.path.as_deref() == Some(path) {
            self.hold(text, path.to_path_buf());
        }
    }

    /// The document of the read view with its geometry, as the last change of it left it.
    pub fn document(&self) -> Option<&super::Document> {
        self.document.as_ref()
    }

    pub(in crate::core::docs::editing::editor) fn change_document(
        &mut self,
        change: super::DocumentChange,
    ) {
        if self
            .document
            .as_ref()
            .is_some_and(|d| d.path() != change.path.as_path())
        {
            self.end_asks();
        }
        // The text that the note pane holds is read from its editor, with no line copied (DOC-1).
        let held = change.body.is_some_and(|b| b.held)
            && self.draft.path.as_deref() == Some(change.path.as_path());
        let before = self.document.take();
        self.document = Some(if held {
            super::Document::held(before, change, &self.draft.editor)
        } else {
            super::Document::update(before, change)
        });
    }

    /// The blocks that the document of the model rendered so far: a test counts the work of a
    /// change (DOC-7).
    #[cfg(any(test, feature = "testing"))]
    pub fn renders(&self) -> usize {
        self.document.as_ref().map_or(0, super::Document::renders)
    }

    /// The geometries that the document of the model made so far: a test counts the work of a
    /// change (DOC-7).
    #[cfg(any(test, feature = "testing"))]
    pub fn geometries(&self) -> usize {
        self.document
            .as_ref()
            .map_or(0, super::Document::geometries)
    }

    pub(in crate::core::docs::editing::editor) fn take_blocks(
        &mut self,
        path: PathBuf,
        kept: markdown::Kept,
    ) {
        self.end_asks();
        self.document = Some(super::Document::of(path, kept));
    }

    pub(in crate::core::docs::editing::editor) fn drop_document(&mut self) {
        self.end_asks();
        self.document = None;
    }

    /// The file of the text in the editor.
    #[cfg(test)]
    pub fn path(&self) -> Option<&PathBuf> {
        self.seen(Pass::Front).path()
    }

    #[cfg(any(test, feature = "testing"))]
    pub fn file(&self) -> Option<&Path> {
        self.seen(Pass::Front).file()
    }

    /// Write mode on a new note: an empty title line, no file yet, not saved (FLOAT-17).
    pub(in crate::core::docs::editing::editor) fn start_new(&mut self) {
        let before = self.active().editor.version();
        self.active_mut().editor = new_note_editor().after(before);
        self.active_mut().path = None;
    }

    /// Write mode on the text of a file. The same text as before keeps the hash of its lines, the key
    /// of the rows of read mode (BUDGET-1).
    pub(in crate::core::docs::editing::editor) fn start_on(&mut self, text: &str, path: PathBuf) {
        let draft = self.active_mut();
        let before = draft.editor.version();
        let same = draft.hash.filter(|(v, _)| {
            *v == before
                && draft
                    .editor
                    .lines
                    .iter()
                    .map(String::as_str)
                    .eq(text.split('\n'))
        });
        draft.editor = document(text).after(before);
        draft.hash = same.map(|(_, hash)| (draft.editor.version(), hash));
        draft.path = Some(path);
    }

    /// Write mode on the text that the note pane holds, as `start_on` with that text: the editor
    /// keeps its lines and its version, so no line is copied, compared or hashed, and the rows of
    /// read mode stay (DOC-1, BUDGET-1). The empty lines at the end go, as from the text of a file.
    pub(in crate::core::docs::editing::editor) fn start_held(&mut self) {
        let e = &mut self.draft.editor;
        e.trim_text_end(true);
        e.as_own_document();
        (e.row, e.col, e.want_x, e.anchor, e.date, e.dirty) = (0, 0, None, None, None, false);
    }

    /// Write mode starts: the status bar shows no save yet.
    pub(in crate::core::docs::editing::editor) fn not_saved(&mut self) {
        self.active_mut().saved_at = None;
    }

    /// The text is on disk in `path`.
    pub(in crate::core::docs::editing::editor) fn saved(
        &mut self,
        path: PathBuf,
        at: chrono::DateTime<Local>,
    ) {
        self.active_mut().editor.dirty = false;
        self.active_mut().saved_at = Some(at);
        self.active_mut().path = Some(path);
    }

    /// The file or the folder `old` is `new` now: the document of the editor follows it (B4B-190).
    pub(in crate::core::docs::editing::editor) fn moved(&mut self, old: &Path, new: &Path) {
        let float = self
            .float
            .iter_mut()
            .flat_map(|float| float.draft.path.iter_mut());
        let paths = self.draft.path.iter_mut().chain(float);
        let moved = |path: &Path| {
            path.strip_prefix(old).ok().map(|rest| {
                if rest.as_os_str().is_empty() {
                    new.to_path_buf()
                } else {
                    new.join(rest)
                }
            })
        };
        paths.for_each(|path| *path = moved(path).unwrap_or_else(|| path.clone()));
    }

    #[cfg(test)]
    pub fn saved_at(&self) -> Option<DateTime<Local>> {
        self.seen(Pass::Front).saved_at()
    }

    /// The question before the undo of an external change is open (UNDO-12).
    pub fn asks_external(&self) -> bool {
        self.seen(Pass::Front).asks_external()
    }

    pub(in crate::core::docs::editing::editor) fn set_asks_external(&mut self, on: bool) {
        self.active_mut().asks_external = on;
    }

    /// A key changed the text now.
    pub(in crate::core::docs::editing::editor) fn touch(&mut self, now: Instant) {
        self.active_mut().last_edit = Some(now);
    }

    /// The time of the last change of the text by a key.
    #[cfg(test)]
    pub fn last_edit(&self) -> Option<Instant> {
        self.seen(Pass::Front).last_edit()
    }

    pub fn idle(&self, now: Instant) -> Duration {
        self.seen(Pass::Front).idle(now)
    }

    #[cfg(any(test, feature = "testing"))]
    pub fn float(&self) -> Option<&Float> {
        self.float.as_ref()
    }

    pub(in crate::core::docs::editing::editor) fn take_float(&mut self) -> Option<Float> {
        self.float.take()
    }

    /// A new float: its number is the count of the floats opened, with it.
    pub(in crate::core::docs::editing::editor) fn open_float(&mut self, float: Float) {
        self.floats += 1;
        self.float = Some(float);
    }

    /// The number of the open float among the floats that this writer opened: a float that opens
    /// at the same time as one before it still has a number of its own (VIEW-6).
    #[cfg(any(test, feature = "testing"))]
    pub fn float_number(&self) -> Option<u64> {
        self.seen(Pass::Front).float_number()
    }
}

#[path = "writer_active.rs"]
mod active;
#[path = "writer_document_facts.rs"]
mod document_facts;
#[path = "writer_facts.rs"]
mod facts;
#[path = "writer_fit_facts.rs"]
mod fit_facts;
#[path = "writer_map_facts.rs"]
mod map_facts;
#[path = "writer_notes.rs"]
mod notes;
#[path = "pass.rs"]
mod pass;
#[path = "writer_pass_facts.rs"]
mod pass_facts;
#[path = "writer_place_facts.rs"]
mod place_facts;
#[path = "writer_read_facts.rs"]
mod read_facts;
#[path = "writer_say.rs"]
mod say;
pub use pass::Pass;

#[cfg(test)]
#[path = "writer_tests.rs"]
mod tests;
