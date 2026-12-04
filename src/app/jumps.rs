//! Jumps inside a document (docs/zendo/panes/jumps.md): a link to a place of the open document
//! moves the cursor there in the same tab, and a back button at the line where it landed leads back.
use super::*;
use crate::setup::doc_tabs::Jump;
use crate::setup::state::LastDoc;

impl App {
    /// The note pane shows the document `p`, in any version.
    pub(crate) fn shows(&self, p: &Path) -> bool {
        self.files.current().is_some_and(|c| self.doc_key(c) == self.doc_key(p))
    }

    /// A link to the line `line` of the open document: the cursor goes there, and the place before
    /// is the way back (JUMP-1, JUMP-4).
    pub(crate) fn jump_in_doc(&mut self, line: u32) {
        if !self.saved_for_tab() {
            return;
        }
        let Some(path) = self.files.current().map(|c| self.doc_key(c)) else { return };
        let back = LastDoc { path, scroll: self.reader.scroll(), row: self.reader.row(), col: self.reader.col() };
        self.jump_to_line(line);
        self.focus = Focus::Note;
        // A line past the end jumped to the last line: the button stands there.
        let line = line.min(self.note().map_or(1, |n| n.body.lines().count().max(1) as u32));
        self.tabs_mut().push_jump(Jump { back, line });
    }

    /// The last jump inside the open document: its back button shows (JUMP-1).
    pub fn last_jump(&self) -> Option<&Jump> {
        let key = self.doc_key(self.files.current()?);
        self.tabs()?.last_jump(&key)
    }

    /// The action `read.jump_back` or a click on the back button: back to the place of the last
    /// jump (JUMP-2). False when the document has no jump.
    pub(crate) fn jump_back(&mut self) -> bool {
        let Some(key) = self.files.current().map(|c| self.doc_key(c)) else { return false };
        let Some(j) = self.tabs_mut().pop_jump(&key) else { return false };
        self.reader.set_place(j.back.scroll, j.back.row, j.back.col);
        true
    }

    /// A click on the back button (JUMP-2). True when it hit the button.
    pub(crate) fn click_back_at(&mut self, x: u16, y: u16) -> bool {
        // A question or the float over the screen takes the press.
        let over = self.music.asking || self.writer.asks_external() || self.writer.float().is_some();
        let hit = self.frame.back_button().is_some_and(|r| r.contains(ratatui::layout::Position::new(x, y)));
        hit && self.mode == Mode::Read && !over && self.jump_back()
    }
}
