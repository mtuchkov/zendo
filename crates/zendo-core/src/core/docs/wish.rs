//! What the root asks of the docs group, which the group decides with its own facts (ADR 0048,
//! rule 2): the root names the act, and the group chooses what its editors, its library and its
//! writes do, by write mode, the float, the document of the editor in front and the large document
//! that shows. Each act tells what the messages of the children that it gives tell.
use super::{Docs, Msg, Out};
use crate::core::app::Mode;
use crate::core::shared::large_doc::Step;
use crate::core::shared::{AfterWrite, At};
use std::time::Duration;

/// An act that the root asks of the docs group.
#[derive(Debug)]
pub enum Wish {
    /// The editor in front resumes the stored history of its document; with no file yet, nothing
    /// (UNDO-4, UNDO-6).
    ResumeLog,
    /// `step` goes on when the writes of the document of the editor in front settle: the group
    /// tells `WritesWait` while one waits; with no file, nothing (UNDO-12).
    WritesThen(AfterWrite),
    /// A selection by rows goes on from its anchor, or starts at the cursor (NOTE-17).
    Anchor,
    /// The editor in front writes after a pause of `pause` since its last edit: the group tells
    /// `Autosave` with the time of that edit while write mode has changes (NOTE-3).
    Autosave(Duration),
    /// A paste of `text` that the runtime read for the editor: with no write mode and no float
    /// it goes nowhere (DOC-1).
    Paste(String),
    /// The chat takes the screen: the editor in front leaves for read mode, but write mode stays
    /// (PANES-15).
    ChatShows,
    /// `i` or enter on a large document that the note pane shows, with no held key: its write
    /// mode starts in a view of `height` rows, and the group tells `LargeWrites` (DOC-32).
    LargeStart { height: usize },
    /// The delta pane wants the diff of the input `key` at `width` for the document of the note
    /// pane (ASYNC-4, VIEW-4).
    WantDiff { key: u64, width: usize },
}

impl Docs {
    /// The act that the root asks: the group decides it with its facts (ADR 0048, rule 2).
    pub(super) fn wish(&mut self, wish: Wish, at: At) -> Vec<Out> {
        match wish {
            Wish::ResumeLog => self
                .edit_rel()
                .map_or_else(Vec::new, |rel| self.route(Msg::editor_resume_log(rel), at)),
            Wish::WritesThen(step) => match self.edit_path().cloned() {
                Some(path) => self.route(Msg::writes_then(path, step), at),
                None => Vec::new(),
            },
            Wish::Anchor => self.route(Msg::editor_anchor(self.edit_anchor()), at),
            Wish::Autosave(pause) => self.autosave(pause, at),
            Wish::Paste(text) => self.paste(text, at),
            Wish::ChatShows if self.writing() => Vec::new(),
            Wish::ChatShows => self.route(Msg::editor_mode(Mode::Read), at),
            Wish::LargeStart { height } => self.large_start(height, at),
            Wish::WantDiff { key, width } => {
                let path = self.library_view().current.cloned().unwrap_or_default();
                self.route(Msg::work_want_diff(path, key, width), at)
            }
        }
    }

    /// The file of the editor in front in the repository, as the store of the history names it.
    fn edit_rel(&self) -> Option<String> {
        let path = self.edit_path()?;
        let root = self.library_view().root;
        Some(
            path.strip_prefix(root)
                .unwrap_or(path)
                .display()
                .to_string(),
        )
    }

    /// Write mode with changes and no edit for `pause`: the save is due.
    fn autosave(&self, pause: Duration, at: At) -> Vec<Out> {
        let due = self.writing() && self.edit_dirty() && self.idle(at.instant) > pause;
        if due {
            vec![Out::Autosave(self.last_edit())]
        } else {
            Vec::new()
        }
    }

    /// The text goes in at the cursor of write mode or of the float, and the autosave waits.
    fn paste(&mut self, text: String, at: At) -> Vec<Out> {
        if !self.writing() && !self.float_open() {
            return Vec::new();
        }
        let mut outs = self.route(Msg::editor_type_str(text), at);
        outs.extend(self.route(Msg::editor_touch(), at));
        outs
    }

    /// Write mode on the large document that shows, while no key is held over it.
    fn large_start(&mut self, height: usize, at: At) -> Vec<Out> {
        if !self.large_shows() || self.library_view().peek.is_some() {
            return Vec::new();
        }
        let mut outs = self.route(Msg::large_write(Step::Start, height), at);
        outs.push(Out::LargeWrites);
        outs
    }
}

#[cfg(test)]
#[path = "wish_tests.rs"]
mod tests;
