//! What the root asks of the docs group about the large documents: plain answers, so that the root
//! names no type of them (COMP-2, VIEW-1). The decisions are messages of the large documents.
use super::Docs;
use crate::core::shared::large_draw::Draw;

impl Docs {
    /// A read view of a large document is open, also when the note pane shows another document
    /// already: the view then closes at the next fit.
    pub fn large_open(&self) -> bool {
        self.large.shown().is_some()
    }

    /// A view of a large document is open, and the note pane shows another document: the view
    /// closes with its owner at the next fit.
    pub(super) fn view_left(&self) -> bool {
        self.large_open() && self.large_view().is_none()
    }

    /// The note pane shows a large document.
    pub fn large_shows(&self) -> bool {
        self.large_view().is_some()
    }

    /// Write mode is on in the large document that the note pane shows (DOC-32).
    pub fn large_writes(&self) -> bool {
        self.large_view().is_some() && self.large.writes()
    }

    /// The lines of the large document that the note pane shows, once a scan that started after
    /// its last open counted them (A6W-120).
    pub fn large_lines(&self) -> Option<usize> {
        let view = self.large_view()?;
        self.large.get(view.doc())?.counted()
    }

    /// A save of a large document runs, or waits for a scan: the exit waits for it (WRITE-7).
    pub fn large_saving(&self) -> bool {
        self.large.saving()
    }

    /// Edits of the large document that the note pane shows wait for their autosave (WRITE-9).
    pub fn large_autosave_waits(&self) -> bool {
        self.large
            .writing()
            .is_some_and(|writing| writing.changed_since_save() && !writing.saving())
    }

    /// What the screen draws of the large document that the note pane shows, in `height` lines.
    pub fn large_draw(&self, height: usize) -> Option<Draw<'_>> {
        self.large_view()?;
        self.large.draw(height)
    }
}
