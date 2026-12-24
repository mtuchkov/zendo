//! The pass of a reader of the writer (FLOAT-8, VIEW-1): while a float is open, the screen behind
//! it shows the note pane as its editor, and the float is the editor in front. A reader says which
//! one it looks at; the model is the same for both.
use super::{Draft, Writer};
use crate::core::docs::editor::{Document, Float, Mode, Reader, Say};
use crate::text::editor::Editor;
use chrono::{DateTime, Local};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Which editor of the writer a reader looks at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pass {
    /// The screen: the note pane is its editor, and a float that is open is not on it.
    Screen,
    /// What is in front: the active editor, the float while one is open (ACTIVE-2).
    #[default]
    Front,
}

/// The writer as one pass sees it.
#[derive(Clone, Copy)]
pub struct Seen<'a> {
    writer: &'a Writer,
    pass: Pass,
}

impl Writer {
    /// The writer as the pass `pass` sees it.
    pub fn seen(&self, pass: Pass) -> Seen<'_> {
        Seen { writer: self, pass }
    }
}

impl<'a> Seen<'a> {
    /// The float, in front; the screen has none.
    pub fn float(&self) -> Option<&'a Float> {
        self.writer
            .float
            .as_ref()
            .filter(|_| self.pass == Pass::Front)
    }

    /// The draft of the editor: the float in front while one is open, else the note pane.
    fn draft(&self) -> &'a Draft {
        self.float()
            .map_or(&self.writer.draft, |float| &float.draft)
    }

    /// The number of the float among the floats that the writer opened (VIEW-6).
    pub fn float_number(&self) -> Option<u64> {
        self.float().map(|_| self.writer.floats)
    }

    /// The mode of the editor: write mode in the float, else the mode of the note pane (ACTIVE-2).
    pub fn mode(&self) -> Mode {
        if self.float().is_some() {
            Mode::Write
        } else {
            self.writer.mode
        }
    }

    /// The reader of the editor: the cursor, the selection and the scroll.
    pub fn reader(&self) -> &'a Reader {
        self.float()
            .map_or(&self.writer.reader, |float| &float.reader)
    }

    pub fn editor(&self) -> &'a Editor {
        &self.draft().editor
    }

    /// The file of the text in the editor.
    pub fn path(&self) -> Option<&'a PathBuf> {
        self.draft().path.as_ref()
    }

    pub fn file(&self) -> Option<&'a Path> {
        self.draft().path.as_deref()
    }

    pub fn saved_at(&self) -> Option<DateTime<Local>> {
        self.draft().saved_at
    }

    /// The question before the undo of an external change is open (UNDO-12).
    pub fn asks_external(&self) -> bool {
        self.draft().asks_external
    }

    /// The time of the last change of the text by a key.
    pub fn last_edit(&self) -> Option<Instant> {
        self.draft().last_edit
    }

    pub fn idle(&self, now: Instant) -> Duration {
        // A text that no key changed is idle since ever.
        self.draft()
            .last_edit
            .map_or(Duration::MAX, |at| now.saturating_duration_since(at))
    }

    /// What no pass changes: the document of the read view, the held text and the arrow of "say
    /// it here" are of the note pane.
    pub fn document(&self) -> Option<&'a Document> {
        self.writer.document()
    }

    /// The document of write mode of the editor: the one of the float in front, else the one of
    /// the note pane (DOC-7).
    pub fn written_document(&self) -> Option<&'a Document> {
        self.float()
            .map_or(self.writer.document(), |float| float.document.as_ref())
    }

    pub fn held(&self) -> Option<(&'a Path, &'a Editor)> {
        self.writer.held()
    }

    pub fn held_hash(&self) -> Option<u64> {
        self.writer.held_hash()
    }

    pub fn say(&self) -> Option<&'a Say> {
        self.writer.say()
    }
}

#[cfg(test)]
#[path = "pass_tests.rs"]
mod tests;
