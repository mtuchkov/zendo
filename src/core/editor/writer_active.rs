//! The two editors of the writer: the note pane and the float. The active one takes the keys;
//! a change of a document from outside reaches each editor that holds it.
use super::{Draft, Writer};
use crate::core::editor::{Mode, Reader};
use std::path::{Path, PathBuf};

impl Writer {
    /// The draft of the active editor: the float while one is open, else the note pane.
    pub(super) fn active(&self) -> &Draft {
        self.float.as_ref().map_or(&self.draft, |float| &float.draft)
    }

    pub(in crate::core::editor) fn active_mut(&mut self) -> &mut Draft {
        match &mut self.float {
            Some(float) => &mut float.draft,
            None => &mut self.draft,
        }
    }

    /// The mode of the active editor: write mode in the float, else the mode of the note pane
    /// (ACTIVE-2).
    pub fn mode(&self) -> Mode {
        if self.float.is_some() { Mode::Write } else { self.mode }
    }

    /// The mode of the note pane. When write mode ends, the pane holds its text as a save
    /// leaves it, with the end trimmed (DOC-1, UNDO-6).
    pub(in crate::core::editor) fn set_mode(&mut self, mode: Mode) {
        let ends_write = self.mode == Mode::Write && mode != Mode::Write;
        self.mode = mode;
        if ends_write {
            self.keep_saved();
        }
    }

    /// The view of the active editor: the cursor, the selection and the scroll.
    pub fn view(&self) -> &Reader {
        self.float.as_ref().map_or(&self.view, |float| &float.view)
    }

    pub(in crate::core::editor) fn view_mut(&mut self) -> &mut Reader {
        match &mut self.float {
            Some(float) => &mut float.view,
            None => &mut self.view,
        }
    }

    /// The float steps aside: the note pane is the active editor, as on the screen behind the
    /// float (FLOAT-8).
    pub(in crate::core::editor) fn float_aside(&mut self) {
        self.aside = self.float.take().or(self.aside.take());
    }

    /// The float that stepped aside is back, over `rect` of the screen when one is given.
    pub(in crate::core::editor) fn float_back(&mut self, rect: Option<ratatui::layout::Rect>) {
        let Some(mut float) = self.aside.take() else { return };
        float.rect = rect.unwrap_or(float.rect);
        self.float = Some(float);
    }

    /// The drafts of the editors that write the document `path`: the float, and the note pane in
    /// write mode.
    fn holding<'a>(&'a mut self, path: &'a Path) -> impl Iterator<Item = &'a mut Draft> + 'a {
        let pane = (self.mode == Mode::Write).then_some(&mut self.draft);
        let float = self.float.as_mut().map(|float| &mut float.draft);
        pane.into_iter().chain(float).filter(move |draft| draft.path.as_deref() == Some(path))
    }

    /// The documents that the editors hold: the one of the float, and the one of the note pane.
    pub fn written_docs(&self) -> Vec<PathBuf> {
        let pane = self.draft.path.clone();
        pane.into_iter().chain(self.float.as_ref().and_then(|float| float.draft.path.clone())).collect()
    }

    /// The document `path` changed outside the editors: each one that writes it takes the change
    /// as one external operation, with its text that is not saved moved over it (UNDO-13); the
    /// note pane in read mode takes it as its new text.
    pub(in crate::core::editor) fn external(&mut self, path: &Path, text: &str) {
        self.rebase(text, path);
        for draft in self.holding(path) {
            draft.editor.external(text);
        }
    }

    /// The write of `path` failed: each editor that writes it keeps its text as not saved
    /// (WRITE-3).
    pub(in crate::core::editor) fn not_written(&mut self, path: &Path) {
        self.holding(path).for_each(|draft| draft.editor.dirty = true);
    }
}
