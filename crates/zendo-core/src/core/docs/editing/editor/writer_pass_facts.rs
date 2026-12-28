//! What the parent asks of the editor that one pass looks at (COMP-2, FLOAT-8, VIEW-1): while a
//! float is open, the screen pass looks at the note pane behind it and the front at the float. The
//! answers are plain: the parent decides and draws from them, and reads no reader, draft or float
//! of the model.
use super::{Pass, Writer};
use crate::core::docs::editing::editor::Mode;
use crate::core::shared::doc_facts::Save;
use chrono::{DateTime, Local};
use ratatui::layout::Rect;
use std::path::PathBuf;
use std::time::Instant;

impl Writer {
    /// The files of the editors with a change that no save wrote: the note pane and the float,
    /// each with its own draft (FILES-129).
    pub fn unsaved_docs(&self) -> Vec<PathBuf> {
        let seen = [Pass::Screen, Pass::Front].map(|pass| self.seen(pass));
        let dirty = seen.into_iter().filter(|seen| seen.editor().dirty);
        dirty.filter_map(|seen| seen.path().cloned()).collect()
    }

    /// The editor of the pass is in write mode: the float, or the note pane in write mode
    /// (ACTIVE-2).
    pub fn writes_in(&self, pass: Pass) -> bool {
        self.seen(pass).mode() == Mode::Write
    }

    /// The pass sees a float: the front while one is open; the screen sees none (FLOAT-8).
    pub fn float_in(&self, pass: Pass) -> bool {
        self.seen(pass).float().is_some()
    }

    /// The area of the float that the pass sees, in the last frame.
    pub fn float_rect_in(&self, pass: Pass) -> Option<Rect> {
        self.seen(pass).float().map(|float| float.rect)
    }

    /// The error that the float of the pass shows in place of the note (PROFILE-16).
    pub fn float_error_in(&self, pass: Pass) -> Option<String> {
        self.seen(pass)
            .float()
            .and_then(|float| float.error.clone())
    }

    /// When the user opened the float that the pass sees (FLOAT-7).
    pub fn float_opened_in(&self, pass: Pass) -> Option<DateTime<Local>> {
        self.seen(pass).float().map(|float| float.opened)
    }

    /// The file of the text of the editor of the pass; none before the first save of a new note.
    pub fn path_in(&self, pass: Pass) -> Option<&PathBuf> {
        self.seen(pass).path()
    }

    /// The text of the editor of the pass.
    pub fn text_in(&self, pass: Pass) -> String {
        self.seen(pass).editor().text()
    }

    /// The source line of the cursor of the editor of the pass.
    pub fn cursor_line_in(&self, pass: Pass) -> Option<&str> {
        let e = self.seen(pass).editor();
        e.lines.get(e.row).map(String::as_str)
    }

    /// The source lines of the text of the editor of the pass.
    pub fn lines_in(&self, pass: Pass) -> &[String] {
        &self.seen(pass).editor().lines
    }

    /// The cursor of write mode of the editor of the pass: a source line and a char.
    pub fn cursor_in(&self, pass: Pass) -> (usize, usize) {
        let e = self.seen(pass).editor();
        (e.row, e.col)
    }

    /// The selection of write mode of the editor of the pass, start before end.
    pub fn selection_in(&self, pass: Pass) -> Option<((usize, usize), (usize, usize))> {
        self.seen(pass).editor().selection()
    }

    /// The source line of the mark of "say it here" while it is in the file of the editor of the
    /// pass.
    pub fn say_line_in(&self, pass: Pass) -> Option<usize> {
        let seen = self.seen(pass);
        let say = seen.say().filter(|s| seen.path() == Some(&s.path))?;
        Some(say.line)
    }

    /// The version of the text of the editor of the pass: a new edit gives a new one.
    pub fn version_in(&self, pass: Pass) -> u64 {
        self.seen(pass).editor().version()
    }

    /// The time of the last change of the text of the editor of the pass by a key.
    pub fn last_edit_in(&self, pass: Pass) -> Option<Instant> {
        self.seen(pass).last_edit()
    }

    /// The state of the save of the editor of the pass: a change that no save wrote, the time of the
    /// last save of this run, and whether the text has a file.
    pub fn save_in(&self, pass: Pass) -> Save {
        let seen = self.seen(pass);
        Save {
            dirty: seen.editor().dirty,
            saved_at: seen.saved_at(),
            file: seen.path().is_some(),
        }
    }

    /// Write mode of the editor of the pass has a selection.
    pub fn text_selected_in(&self, pass: Pass) -> bool {
        self.seen(pass).editor().selection().is_some()
    }

    /// Read mode of the editor of the pass has a selection: the read cursor has another end.
    pub fn read_selects_in(&self, pass: Pass) -> bool {
        self.seen(pass).reader().anchor().is_some()
    }

    /// The first row of the screen of the editor of the pass.
    pub fn read_scroll_in(&self, pass: Pass) -> usize {
        self.seen(pass).reader().scroll()
    }
}

#[cfg(test)]
#[path = "writer_pass_facts_tests.rs"]
mod tests;
