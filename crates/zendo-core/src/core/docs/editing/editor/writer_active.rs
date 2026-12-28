//! The two editors of the writer: the note pane and the float. The active one takes the keys;
//! a change of a document from outside reaches each editor that holds it.
use super::{Draft, Writer};
use crate::core::docs::editing::editor::{Document, DocumentChange, Mode, Pass, Reader};
use ratatui::layout::Rect;
use std::path::{Path, PathBuf};

impl Writer {
    /// The draft of the active editor: the float while one is open, else the note pane.
    pub(super) fn active(&self) -> &Draft {
        self.float
            .as_ref()
            .map_or(&self.draft, |float| &float.draft)
    }

    pub(in crate::core::docs::editing::editor) fn active_mut(&mut self) -> &mut Draft {
        match &mut self.float {
            Some(float) => &mut float.draft,
            None => &mut self.draft,
        }
    }

    /// The mode of the active editor: write mode in the float, else the mode of the note pane
    /// (ACTIVE-2).
    #[cfg(test)]
    pub fn mode(&self) -> Mode {
        self.seen(Pass::Front).mode()
    }

    /// The mode of the note pane. When write mode ends, the pane holds its text as a save
    /// leaves it, with the end trimmed (DOC-1, UNDO-6).
    pub(in crate::core::docs::editing::editor) fn set_mode(&mut self, mode: Mode) {
        let ends_write = self.mode == Mode::Write && mode != Mode::Write;
        self.mode = mode;
        if ends_write {
            self.keep_saved();
        }
    }

    /// Write mode ended: the text as a save leaves it, its end trimmed in place, with the cursor kept
    /// in it. No line that stays is copied or hashed: the key of read mode comes from the version
    /// of the editor, or from the hash of before when the text is still the one of before; a
    /// trimmed text is the saved text of the loglet, which it takes again (BUDGET-1). A text that
    /// is the saved text already, as one that no save wrote, keeps its end as its file has it, so
    /// that the pane and the disk agree (NOTE-53); only a text with an end to trim is compared.
    fn keep_saved(&mut self) {
        let e = &mut self.draft.editor;
        let end = e.lines.last().map_or("", String::as_str);
        let trims = end.trim_end().len() < end.len() || (end.is_empty() && e.lines.len() > 1);
        if !trims
            || e.logged()
                .split('\n')
                .eq(e.lines.iter().map(String::as_str))
        {
            return;
        }
        if e.trim_text_end(false) {
            e.logged_again();
            e.as_own_document();
            e.row = e.row.min(e.lines.len() - 1);
            e.col = e.col.min(e.lines[e.row].chars().count());
            (e.want_x, e.anchor, e.date, e.dirty) = (None, None, None, false);
        }
    }

    /// The reader of the active editor: the cursor, the selection and the scroll.
    pub fn reader(&self) -> &Reader {
        self.seen(Pass::Front).reader()
    }

    pub(in crate::core::docs::editing::editor) fn reader_mut(&mut self) -> &mut Reader {
        match &mut self.float {
            Some(float) => &mut float.reader,
            None => &mut self.reader,
        }
    }

    /// The document of write mode of the active editor: the one of the float while one is open,
    /// else the one of the note pane (DOC-7).
    fn written_mut(&mut self) -> &mut Option<Document> {
        match &mut self.float {
            Some(float) => &mut float.document,
            None => &mut self.document,
        }
    }

    /// Write mode: the document of the active editor takes the lines of the editor (DOC-7).
    pub(in crate::core::docs::editing::editor) fn write_document(
        &mut self,
        change: DocumentChange,
    ) {
        let before = self.written_mut().take();
        let document = Document::written(before, change, &self.active().editor);
        *self.written_mut() = Some(document);
    }

    /// Write mode: the live block of the document of the active editor follows the cursor line
    /// `at`, with that line as source or not (DOC-7, MODEL-7).
    pub(in crate::core::docs::editing::editor) fn live_document(&mut self, at: (usize, bool)) {
        let moved = |d: &Document| d.live().map(|l| (l.cursor, l.raw)) != Some(at);
        if self.written_mut().as_ref().is_some_and(moved) {
            let document = self.written_mut().take().map(|d| d.with_live(at));
            *self.written_mut() = document;
        }
    }

    /// The live blocks that the documents of write mode rendered so far: a test counts the work of
    /// a key (DOC-7).
    pub fn live_renders(&self) -> usize {
        let float = self
            .float
            .as_ref()
            .and_then(|float| float.document.as_ref());
        self.document
            .iter()
            .chain(float)
            .map(Document::live_renders)
            .sum()
    }

    /// The float stands over `rect` of the screen (FLOAT-8).
    pub(in crate::core::docs::editing::editor) fn place_float(&mut self, rect: Rect) {
        if let Some(float) = &mut self.float {
            float.rect = rect;
        }
    }

    /// One update of the editor of the screen: while it runs, the note pane is the active
    /// editor, also with a float open, which is back as it was after it (FLOAT-8).
    pub(in crate::core::docs::editing::editor) fn on_screen<R>(
        &mut self,
        update: impl FnOnce(&mut Writer) -> R,
    ) -> R {
        let float = self.float.take();
        let out = update(self);
        self.float = float;
        out
    }

    /// The drafts of the editors that write the document `path`: the float, and the note pane in
    /// write mode.
    fn holding<'a>(&'a mut self, path: &'a Path) -> impl Iterator<Item = &'a mut Draft> + 'a {
        let pane = (self.mode == Mode::Write).then_some(&mut self.draft);
        let float = self.float.as_mut().map(|float| &mut float.draft);
        pane.into_iter()
            .chain(float)
            .filter(move |draft| draft.path.as_deref() == Some(path))
    }

    /// The documents that the editors hold: the one of the float, and the one of the note pane.
    pub fn written_docs(&self) -> Vec<PathBuf> {
        let pane = self.draft.path.clone();
        pane.into_iter()
            .chain(
                self.float
                    .as_ref()
                    .and_then(|float| float.draft.path.clone()),
            )
            .collect()
    }

    /// The document `path` changed outside the editors: each one that writes it takes the change
    /// as one external operation, with its text that is not saved moved over it (UNDO-13); the
    /// note pane in read mode takes it as its new text.
    pub(in crate::core::docs::editing::editor) fn external(&mut self, path: &Path, text: &str) {
        self.rebase(text, path);
        for draft in self.holding(path) {
            draft.editor.external(text);
        }
    }

    /// The user chose the version `text` of the document `path` over the text of zendo: each
    /// editor that writes it takes the version as a change from outside after its own text, which
    /// the undo brings back (WRITE-29, UNDO-12).
    pub(in crate::core::docs::editing::editor) fn take(&mut self, path: &Path, text: &str) {
        self.rebase(text, path);
        for draft in self.holding(path) {
            let own = draft.editor.text();
            draft.editor.flush(own.into(), true);
            draft.editor.external(text);
            draft.editor.dirty = false;
        }
    }

    /// The text of the last save and the text of the first editor that writes the document
    /// `path`: what a change from outside meets (WRITE-18).
    pub fn unsaved_of(&self, path: &Path) -> Option<(String, String)> {
        let pane = (self.mode == Mode::Write).then_some(&self.draft);
        let float = self.float.as_ref().map(|float| &float.draft);
        let draft = pane
            .into_iter()
            .chain(float)
            .find(|draft| draft.path.as_deref() == Some(path))?;
        Some((draft.editor.logged().to_string(), draft.editor.text()))
    }

    /// The write of `path` failed: each editor that writes it keeps its text as not saved
    /// (WRITE-3).
    pub(in crate::core::docs::editing::editor) fn not_written(&mut self, path: &Path) {
        self.holding(path)
            .for_each(|draft| draft.editor.dirty = true);
    }
}
