//! What the root asks of the docs group about the editor that one pass of the frame looks at
//! (COMP-2, FLOAT-8, #290): while a float is open, the screen pass looks at the note pane behind it
//! and the front at the float. Plain answers, so that the root reads no type of the editor; the
//! editor answers each from its own model.
use super::Docs;
use crate::core::shared::doc_facts::{CodeRun, Save};
use crate::core::shared::editor_io::CodeAsks;
use crate::core::shared::read_place::Pass;
use chrono::{DateTime, Local};
use ratatui::layout::Rect;
use std::path::{Path, PathBuf};
use std::time::Instant;

impl Docs {
    /// The editor of the pass is in write mode (ACTIVE-2).
    pub fn writes_in(&self, pass: Pass) -> bool {
        self.editing.writes_in(pass)
    }

    /// The pass sees a float: the front while one is open (FLOAT-8).
    pub fn float_in(&self, pass: Pass) -> bool {
        self.editing.float_in(pass)
    }

    /// The area of the float that the pass sees, in the last frame.
    pub fn float_rect_in(&self, pass: Pass) -> Option<Rect> {
        self.editing.float_rect_in(pass)
    }

    /// The error that the float of the pass shows in place of the note (PROFILE-16).
    pub fn float_error_in(&self, pass: Pass) -> Option<String> {
        self.editing.float_error_in(pass)
    }

    /// When the user opened the float that the pass sees (FLOAT-7).
    pub fn float_opened_in(&self, pass: Pass) -> Option<DateTime<Local>> {
        self.editing.float_opened_in(pass)
    }

    /// The file of the text of the editor of the pass; none before the first save of a new note.
    pub fn path_in(&self, pass: Pass) -> Option<&PathBuf> {
        self.editing.path_in(pass)
    }

    /// The text of the editor of the pass.
    pub fn text_in(&self, pass: Pass) -> String {
        self.editing.text_in(pass)
    }

    /// The source line of the cursor of the editor of the pass.
    pub fn cursor_line_in(&self, pass: Pass) -> Option<&str> {
        self.editing.cursor_line_in(pass)
    }

    /// The source lines of the text of the editor of the pass.
    pub fn lines_in(&self, pass: Pass) -> &[String] {
        self.editing.lines_in(pass)
    }

    /// The cursor of write mode of the editor of the pass: a source line and a char.
    pub fn cursor_in(&self, pass: Pass) -> (usize, usize) {
        self.editing.cursor_in(pass)
    }

    /// The selection of write mode of the editor of the pass, start before end.
    pub fn selection_in(&self, pass: Pass) -> Option<((usize, usize), (usize, usize))> {
        self.editing.selection_in(pass)
    }

    /// The source line of the mark of "say it here" while it is in the file of the editor of the
    /// pass.
    pub fn say_line_in(&self, pass: Pass) -> Option<usize> {
        self.editing.say_line_in(pass)
    }

    /// The version of the text of the editor of the pass.
    pub fn version_in(&self, pass: Pass) -> u64 {
        self.editing.version_in(pass)
    }

    /// The time of the last change of the text of the editor of the pass by a key.
    pub fn last_edit_in(&self, pass: Pass) -> Option<Instant> {
        self.editing.last_edit_in(pass)
    }

    /// The state of the save of the editor of the pass: a change that no save wrote, the time of the
    /// last save of this run, and whether the text has a file.
    pub fn save_in(&self, pass: Pass) -> Save {
        self.editing.save_in(pass)
    }

    /// Write mode of the editor of the pass has a selection.
    pub fn text_selected_in(&self, pass: Pass) -> bool {
        self.editing.text_selected_in(pass)
    }

    /// Read mode of the editor of the pass has a selection.
    pub fn read_selects_in(&self, pass: Pass) -> bool {
        self.editing.read_selects_in(pass)
    }

    /// The first row of the screen of the editor of the pass.
    pub fn read_scroll_in(&self, pass: Pass) -> usize {
        self.editing.read_scroll_in(pass)
    }

    /// The asks for the highlight of the code of the window of the editor of the pass, a screen of
    /// `height` rows around it (DOC-3, ASYNC-4).
    pub fn highlight_asks_in(&self, pass: Pass, height: usize) -> CodeAsks {
        self.editing.highlight_asks_in(pass, height)
    }

    /// The run of code of the line `line` of the code file `path` while the note pane holds it
    /// with the text `text` there (LINK-5): its language, whether every line highlights, the line
    /// in the run and the hashes of its chunks.
    pub fn code_line_run(&self, at: (&Path, usize), text: &str) -> Option<CodeRun> {
        self.editing.code_line_run(at, text)
    }
}

#[cfg(test)]
#[path = "editor_pass_queries_tests.rs"]
mod tests;
