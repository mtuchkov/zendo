//! What the root asks of the docs group about the editor that one pass of the frame looks at
//! (COMP-2, FLOAT-8, #290): while a float is open, the screen pass looks at the note pane behind it
//! and the front at the float. Plain answers, so that the root reads no type of the editor; the
//! editor answers each from its own model.
use super::Docs;
use crate::core::editor::Pass;
use chrono::{DateTime, Local};
use ratatui::layout::Rect;
use std::path::PathBuf;
use std::time::Instant;

impl Docs {
    /// The editor of the pass is in write mode (ACTIVE-2).
    pub fn writes_in(&self, pass: Pass) -> bool {
        self.writer.writes_in(pass)
    }

    /// The pass sees a float: the front while one is open (FLOAT-8).
    pub fn float_in(&self, pass: Pass) -> bool {
        self.writer.float_in(pass)
    }

    /// The area of the float that the pass sees, in the last frame.
    pub fn float_rect_in(&self, pass: Pass) -> Option<Rect> {
        self.writer.float_rect_in(pass)
    }

    /// The error that the float of the pass shows in place of the note (PROFILE-16).
    pub fn float_error_in(&self, pass: Pass) -> Option<String> {
        self.writer.float_error_in(pass)
    }

    /// When the user opened the float that the pass sees (FLOAT-7).
    pub fn float_opened_in(&self, pass: Pass) -> Option<DateTime<Local>> {
        self.writer.float_opened_in(pass)
    }

    /// The file of the text of the editor of the pass; none before the first save of a new note.
    pub fn path_in(&self, pass: Pass) -> Option<&PathBuf> {
        self.writer.path_in(pass)
    }

    /// The text of the editor of the pass.
    pub fn text_in(&self, pass: Pass) -> String {
        self.writer.text_in(pass)
    }

    /// The source line of the cursor of the editor of the pass.
    pub fn cursor_line_in(&self, pass: Pass) -> Option<&str> {
        self.writer.cursor_line_in(pass)
    }

    /// The version of the text of the editor of the pass.
    pub fn version_in(&self, pass: Pass) -> u64 {
        self.writer.version_in(pass)
    }

    /// The time of the last change of the text of the editor of the pass by a key.
    pub fn last_edit_in(&self, pass: Pass) -> Option<Instant> {
        self.writer.last_edit_in(pass)
    }

    /// The state of the save of the editor of the pass: a change that no save wrote, the time of the
    /// last save of this run, and whether the text has a file.
    pub fn save_in(&self, pass: Pass) -> (bool, Option<DateTime<Local>>, bool) {
        self.writer.save_in(pass)
    }

    /// Write mode of the editor of the pass has a selection.
    pub fn text_selected_in(&self, pass: Pass) -> bool {
        self.writer.text_selected_in(pass)
    }

    /// Read mode of the editor of the pass has a selection.
    pub fn read_selects_in(&self, pass: Pass) -> bool {
        self.writer.read_selects_in(pass)
    }

    /// The first row of the screen of the editor of the pass.
    pub fn read_scroll_in(&self, pass: Pass) -> usize {
        self.writer.read_scroll_in(pass)
    }
}

#[cfg(test)]
#[path = "editor_pass_queries_tests.rs"]
mod tests;
