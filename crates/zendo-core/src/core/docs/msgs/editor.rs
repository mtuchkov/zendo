//! The messages of the editor that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::{Msg, editing};
use crate::core::shared::AfterWrite;
use crate::core::shared::edit_mode::Mode;
use crate::core::shared::editor_io::{Change as DocumentChange, Comments, Key};
use crate::text::shared as text_shared;
use ratatui::layout::Rect;
use std::path::PathBuf;

impl Msg {
    /// A new line: prose parts the paragraph, goes on with the list and closes a fence; code keeps
    /// the indent (TEXT-19).
    pub fn editor_newline() -> Msg {
        Msg::Editing(editing::Msg::editor_newline())
    }

    /// One line end that read mode joins: the paragraph goes on (TEXT-22).
    pub fn editor_line_end() -> Msg {
        Msg::Editing(editing::Msg::editor_line_end())
    }

    /// A key that the editor takes as text: a typed char, or a key of the date selector (TEXT-15,
    /// TEXT-16, TEXT-17).
    pub fn editor_key(key: Key) -> Msg {
        Msg::Editing(editing::Msg::editor_key(key))
    }

    /// The message `Backspace` of the editor.
    pub fn editor_backspace() -> Msg {
        Msg::Editing(editing::Msg::editor_backspace())
    }

    /// The message `Delete` of the editor.
    pub fn editor_delete() -> Msg {
        Msg::Editing(editing::Msg::editor_delete())
    }

    /// The cursor one char left or right; the selection goes.
    pub fn editor_left() -> Msg {
        Msg::Editing(editing::Msg::editor_left())
    }

    /// The message `Right` of the editor.
    pub fn editor_right() -> Msg {
        Msg::Editing(editing::Msg::editor_right())
    }

    /// The message `Indent` of the editor.
    pub fn editor_indent() -> Msg {
        Msg::Editing(editing::Msg::editor_indent())
    }

    /// The selection goes, before a move by the rows of the view.
    pub fn editor_unselect() -> Msg {
        Msg::Editing(editing::Msg::editor_unselect())
    }

    /// The cursor `delta` lines up or down in a text `width` chars wide, where the view has no
    /// rows for it.
    pub fn editor_vertical(delta: isize, width: usize) -> Msg {
        Msg::Editing(editing::Msg::editor_vertical(delta, width))
    }

    /// The cursor goes to a char of a row of the view; `want_x` is the column it keeps.
    pub fn editor_place(row: usize, col: usize, want_x: usize) -> Msg {
        Msg::Editing(editing::Msg::editor_place(row, col, want_x))
    }

    /// The selection starts at `at` (a selection by rows). The root sends `Wish::Anchor`; this
    /// stays public for the flow tests, which set the anchor of a selection.
    pub fn editor_anchor(at: (usize, usize)) -> Msg {
        Msg::Editing(editing::Msg::editor_anchor(at))
    }

    /// A shared action of the rich editors: copy, cut, bold, italic, underline, delete a word, a
    /// move in the line (TEXT-4, TEXT-5, TEXT-6).
    pub fn editor_rich(action: &'static str) -> Msg {
        Msg::Editing(editing::Msg::editor_rich(action))
    }

    /// Text that goes in at the cursor: a paste, an output, a field.
    pub fn editor_type_str(text: String) -> Msg {
        Msg::Editing(editing::Msg::editor_type_str(text))
    }

    /// The mode of the active editor (ACTIVE-2).
    pub fn editor_mode(mode: Mode) -> Msg {
        Msg::Editing(editing::Msg::editor_mode(mode))
    }

    /// The text changed at the time of the update: the autosave waits for a pause.
    pub fn editor_touch() -> Msg {
        Msg::Editing(editing::Msg::editor_touch())
    }

    /// The text, the head or the width of the read view changed: the blocks that changed render
    /// again (DOC-2, DOC-7). The root sends `Fit::Read`; this stays public for the flow tests,
    /// which give the read view a document of their own.
    pub fn editor_document(change: Box<DocumentChange>) -> Msg {
        Msg::Editing(editing::Msg::editor_document(change))
    }

    /// Write mode: the document of the read view takes the lines of the editor, with the key, the
    /// width and the limit of the change; its `src` is empty (DOC-7).
    pub(in crate::core::docs) fn editor_written(change: Box<DocumentChange>) -> Msg {
        Msg::Editing(editing::Msg::editor_written(change))
    }

    /// Write mode: the live block follows the cursor line, which shows as source or not (DOC-7).
    pub(in crate::core::docs) fn editor_live(line: (usize, bool)) -> Msg {
        Msg::Editing(editing::Msg::editor_live(line))
    }

    /// The core asks a source for the annotations of the document of the note pane, with the
    /// places of the structure, a source line and its rows, reserved at once (DOC-20).
    pub fn editor_ask_annotations(places: Vec<(usize, usize)>) -> Msg {
        Msg::Editing(editing::Msg::editor_ask_annotations(places))
    }

    /// The comments of documentation of the code file of the note pane, from its language server
    /// (FILES-119, FILES-120).
    pub fn editor_comments(comments: Box<Comments>) -> Msg {
        Msg::Editing(editing::Msg::editor_comments(comments))
    }

    /// No document shows: the model keeps no rows (DOC-2).
    pub fn editor_no_document() -> Msg {
        Msg::Editing(editing::Msg::editor_no_document())
    }

    /// Read mode: the note pane holds the open document `path` with `text` (DOC-1). The root sends
    /// `Fit::Hold`; this stays public for the tests of the view and of the driver.
    pub fn editor_hold(path: PathBuf, text: String) -> Msg {
        Msg::Editing(editing::Msg::editor_hold(path, text))
    }

    /// A new note, or the document `path` with `text`, in the editor of the note pane; a large
    /// document asks for the room of its first save (BUDGET-1).
    pub fn editor_start_new() -> Msg {
        Msg::Editing(editing::Msg::editor_start_new())
    }

    /// The message `StartOn` of the editor.
    pub fn editor_start_on(text: String, path: PathBuf) -> Msg {
        Msg::Editing(editing::Msg::editor_start_on(text, path))
    }

    /// Write mode on the text that the note pane holds, in its editor (DOC-1, BUDGET-1); a large
    /// document asks for the room of its first save.
    pub fn editor_start_held() -> Msg {
        Msg::Editing(editing::Msg::editor_start_held())
    }

    /// The text is on disk in `path` since the time of the update.
    pub fn editor_saved(path: PathBuf) -> Msg {
        Msg::Editing(editing::Msg::editor_saved(path))
    }

    /// The text as it goes to disk: the history keeps it as saved, and shares it; `whole`: the text
    /// is the text of the editor (BUDGET-1).
    pub fn editor_flush(text: text_shared::Shared, whole: bool) -> Msg {
        Msg::Editing(editing::Msg::editor_flush(text, whole))
    }

    /// The document `path` changed outside: the editor that writes it takes the change.
    pub fn editor_external(path: PathBuf, text: String) -> Msg {
        Msg::Editing(editing::Msg::editor_external(path, text))
    }

    /// The question before the undo of an external change opens or closes (UNDO-12).
    pub fn editor_asks_external(on: bool) -> Msg {
        Msg::Editing(editing::Msg::editor_asks_external(on))
    }

    /// A step that waited for the save before it (UNDO-12, UNDO-16): the undo of a change from
    /// outside asks first; another undo or a redo goes on.
    pub fn editor_after_write(after_write: AfterWrite) -> Msg {
        Msg::Editing(editing::Msg::editor_after_write(after_write))
    }

    /// A file opens in the note pane: the editor in front ends write mode after a save (DOC-12).
    pub fn editor_leave() -> Msg {
        Msg::Editing(editing::Msg::editor_leave())
    }

    /// The user quits: the editor in front saves when it is in write mode (WRITE-7, S76-9).
    pub fn editor_save_writing() -> Msg {
        Msg::Editing(editing::Msg::editor_save_writing())
    }

    /// A job of the agent reads the document: the editor in front saves its typed text first
    /// (WORK-13).
    pub fn editor_save_dirty() -> Msg {
        Msg::Editing(editing::Msg::editor_save_dirty())
    }

    /// The chat opens beside the note pane: read mode stays read mode, and a float in front keeps
    /// the keys (CLAUDE-26, FLOAT-3, FLOAT-10).
    pub fn editor_behind() -> Msg {
        Msg::Editing(editing::Msg::editor_behind())
    }

    /// A place opens in the note pane, or its tab changes: the editor in front ends write mode as
    /// `done` ends it (NAV-2, TABS-11, TABS-16).
    pub fn editor_finish() -> Msg {
        Msg::Editing(editing::Msg::editor_finish())
    }

    /// The external change stays (UNDO-12).
    pub fn editor_keep_external() -> Msg {
        Msg::Editing(editing::Msg::editor_keep_external())
    }

    /// The float opens at the time of the update, or closes (FLOAT-1, FLOAT-3).
    pub fn editor_open_float(error: Option<String>) -> Msg {
        Msg::Editing(editing::Msg::editor_open_float(error))
    }

    /// The message `CloseFloat` of the editor. The root sends `Wish::CloseFloat`; this stays public
    /// for the flow tests, which close a float of their own.
    pub fn editor_close_float() -> Msg {
        Msg::Editing(editing::Msg::editor_close_float())
    }

    /// The float stands over this area of the screen (FLOAT-8).
    pub(in crate::core::docs) fn editor_float_rect(rect: Rect) -> Msg {
        Msg::Editing(editing::Msg::editor_float_rect(rect))
    }

    /// The cursor to line `row`, char `col`, kept in the text (the read cursor goes over).
    pub fn editor_cursor(row: usize, col: usize) -> Msg {
        Msg::Editing(editing::Msg::editor_cursor(row, col))
    }

    /// Line `row` is `text` now (a task box that toggles).
    pub fn editor_line(row: usize, text: String) -> Msg {
        Msg::Editing(editing::Msg::editor_line(row, text))
    }

    /// The text with a new title line: the cursor and the selection stay on their chars
    /// (FLOAT-18, FLOAT-20); the history stays, the next save takes it (UNDO-16).
    pub fn editor_retitle(text: String) -> Msg {
        Msg::Editing(editing::Msg::editor_retitle(text))
    }

    /// Write mode begins on the document `rel`, the one that the editor holds: the editor asks for
    /// its stored history, which comes back as `Resume` (UNDO-4, UNDO-6). The editor does not check
    /// `rel`: the sender names the document of the editor.
    pub(in crate::core::docs) fn editor_resume_log(rel: String) -> Msg {
        Msg::Editing(editing::Msg::editor_resume_log(rel))
    }

    /// A save: the editor makes the text that goes to disk, and gives it (BUDGET-1).
    pub fn editor_save_text() -> Msg {
        Msg::Editing(editing::Msg::editor_save_text())
    }

    /// The user writes a new note in the note pane, as `write` does where no note shows: the
    /// parent starts write mode on an empty text. A step of a test with no key (decision
    /// D3 of #188).
    pub fn editor_write_new() -> Msg {
        Msg::Editing(editing::Msg::editor_write_new())
    }

    /// The write of `path` failed: the text stays, marked as not saved (WRITE-3).
    pub fn editor_not_written(path: PathBuf) -> Msg {
        Msg::Editing(editing::Msg::editor_not_written(path))
    }

    /// Write mode starts on a document: no save yet in this run of the editor.
    pub fn editor_not_saved() -> Msg {
        Msg::Editing(editing::Msg::editor_not_saved())
    }

    /// `c` or `x` on the selection: it is copied, and cut (PANES-37).
    pub fn editor_selected(cut: bool) -> Msg {
        Msg::Editing(editing::Msg::editor_selected(cut))
    }
}
