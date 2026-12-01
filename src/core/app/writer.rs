//! Write mode: the draft in the editor, the new note in a float, the mark of "say it here", and the
//! files that wait for a title or front matter (ADR 0008). The writer does not see the app.
use super::{Float, Mode, Reader, Say};
use crate::text::editor::Editor;
use chrono::{DateTime, Local};
use std::collections::VecDeque;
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
}

impl Draft {
    /// An empty editor, as before write mode.
    fn empty() -> Self {
        Self { editor: document(""), path: None, last_edit: None, saved_at: None, asks_external: false }
    }

    /// A new note: an empty title line, the cursor on the first line of the body (FLOAT-17).
    pub fn new_note() -> Self {
        Self { editor: new_note_editor(), ..Self::empty() }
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
    editor.as_document(text);
    editor
}

pub struct Writer {
    /// The text of the note pane, its view and its mode (ACTIVE-2).
    draft: Draft,
    view: Reader,
    mode: Mode,
    /// `alt-n`: the new note in a float; the screen behind waits in it (FLOAT-1).
    float: Option<Float>,
    /// `ctrl-shift-s`: the arrow in the note, until the answer ends or `esc`.
    say: Option<Say>,
    /// Files to get a title or front matter from the agent, after write mode.
    meta_queue: VecDeque<String>,
}

impl Default for Writer {
    fn default() -> Self {
        Self { draft: Draft::empty(), view: Reader::default(), mode: Mode::default(), float: None, say: None, meta_queue: VecDeque::new() }
    }
}

impl Writer {
    pub fn editor(&self) -> &Editor {
        &self.active().editor
    }

    /// The editor, for the keys that edit the text.
    pub fn editor_mut(&mut self) -> &mut Editor {
        &mut self.active_mut().editor
    }

    /// The file of the text in the editor.
    pub fn path(&self) -> Option<&PathBuf> {
        self.active().path.as_ref()
    }

    pub fn file(&self) -> Option<&Path> {
        self.active().path.as_deref()
    }

    /// Write mode on a new note: an empty title line, no file yet, not saved (FLOAT-17).
    pub fn start_new(&mut self) {
        self.active_mut().editor = new_note_editor();
        self.active_mut().path = None;
    }

    /// Write mode on the text of a file.
    pub fn start_on(&mut self, text: &str, path: PathBuf) {
        self.active_mut().editor = document(text);
        self.active_mut().path = Some(path);
    }

    /// Write mode starts: the status bar shows no save yet.
    pub fn not_saved(&mut self) {
        self.active_mut().saved_at = None;
    }

    /// The text is on disk in `path`.
    pub fn saved(&mut self, path: PathBuf, at: chrono::DateTime<Local>) {
        self.active_mut().editor.dirty = false;
        self.active_mut().saved_at = Some(at);
        self.active_mut().path = Some(path);
    }

    /// The file `old` is `new` now: the document of the editor follows it.
    pub fn moved(&mut self, old: &Path, new: &Path) {
        let float = self.float.iter_mut().flat_map(|float| float.draft.path.iter_mut());
        let paths = self.draft.path.iter_mut().chain(float);
        paths.filter(|path| path.as_path() == old).for_each(|path| *path = new.to_path_buf());
    }

    pub fn saved_at(&self) -> Option<DateTime<Local>> {
        self.active().saved_at
    }

    /// The question before the undo of an external change is open (UNDO-12).
    pub fn asks_external(&self) -> bool {
        self.active().asks_external
    }

    pub fn set_asks_external(&mut self, on: bool) {
        self.active_mut().asks_external = on;
    }

    /// A key changed the text now.
    pub fn touch(&mut self, now: Instant) {
        self.active_mut().last_edit = Some(now);
    }

    /// The last edit was at `at`.
    pub fn edited_at(&mut self, at: Instant) {
        self.active_mut().last_edit = Some(at);
    }

    /// The time of the last change of the text by a key.
    pub fn last_edit(&self) -> Option<Instant> {
        self.active().last_edit
    }

    pub fn idle(&self, now: Instant) -> Duration {
        // A text that no key changed is idle since ever.
        self.active().last_edit.map_or(Duration::MAX, |at| now.saturating_duration_since(at))
    }

    pub fn float(&self) -> Option<&Float> {
        self.float.as_ref()
    }

    pub fn float_mut(&mut self) -> Option<&mut Float> {
        self.float.as_mut()
    }

    pub fn take_float(&mut self) -> Option<Float> {
        self.float.take()
    }

    pub fn set_float(&mut self, float: Float) {
        self.float = Some(float);
    }

    pub fn say(&self) -> Option<&Say> {
        self.say.as_ref()
    }

    pub fn start_say(&mut self, say: Say) {
        self.say = Some(say);
    }

    pub fn end_say(&mut self) {
        self.say = None;
    }

    /// The file waits for a title or front matter from the agent. False when it waits already.
    pub fn ask_meta(&mut self, rel: String) -> bool {
        let new = !self.meta_queue.contains(&rel);
        if new {
            self.meta_queue.push_back(rel);
        }
        new
    }

    pub fn meta_waits(&self, rel: &str) -> bool {
        self.meta_queue.iter().any(|r| r == rel)
    }

    pub fn next_meta(&mut self) -> Option<String> {
        self.meta_queue.pop_front()
    }
}

#[path = "writer_active.rs"]
mod active;

#[cfg(test)]
#[path = "writer_tests.rs"]
mod tests;
