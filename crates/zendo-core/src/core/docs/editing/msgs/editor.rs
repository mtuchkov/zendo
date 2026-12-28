//! The messages of the editor that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::editing::Msg;
use crate::core::docs::editing::editor;
use crate::core::shared::AfterWrite;
use crate::core::shared::edit_mode::Mode;
use crate::core::shared::editor_io::Key;
use crate::text::shared as text_shared;
use ratatui::layout::Rect;
use std::path::PathBuf;

impl Msg {
    /// A new line: prose parts the paragraph, goes on with the list and closes a fence; code keeps
    /// the indent (TEXT-19).
    pub(in crate::core::docs) fn editor_newline() -> Msg {
        Msg::Editor(editor::Msg::Newline)
    }

    /// One line end that read mode joins: the paragraph goes on (TEXT-22).
    pub(in crate::core::docs) fn editor_line_end() -> Msg {
        Msg::Editor(editor::Msg::LineEnd)
    }

    /// A key that the editor takes as text: a typed char, or a key of the date selector (TEXT-15,
    /// TEXT-16, TEXT-17).
    pub(in crate::core::docs) fn editor_key(key: Key) -> Msg {
        Msg::Editor(editor::Msg::Key(key))
    }

    /// The message `Backspace` of the editor.
    pub(in crate::core::docs) fn editor_backspace() -> Msg {
        Msg::Editor(editor::Msg::Backspace)
    }

    /// The message `Delete` of the editor.
    pub(in crate::core::docs) fn editor_delete() -> Msg {
        Msg::Editor(editor::Msg::Delete)
    }

    /// The cursor one char left or right; the selection goes.
    pub(in crate::core::docs) fn editor_left() -> Msg {
        Msg::Editor(editor::Msg::Left)
    }

    /// The message `Right` of the editor.
    pub(in crate::core::docs) fn editor_right() -> Msg {
        Msg::Editor(editor::Msg::Right)
    }

    /// The message `Indent` of the editor.
    pub(in crate::core::docs) fn editor_indent() -> Msg {
        Msg::Editor(editor::Msg::Indent)
    }

    /// The selection goes, before a move by the rows of the view.
    pub(in crate::core::docs) fn editor_unselect() -> Msg {
        Msg::Editor(editor::Msg::Unselect)
    }

    /// The cursor `delta` lines up or down in a text `width` chars wide, where the view has no
    /// rows for it.
    pub(in crate::core::docs) fn editor_vertical(delta: isize, width: usize) -> Msg {
        Msg::Editor(editor::Msg::Vertical { delta, width })
    }

    /// The cursor goes to a char of a row of the view; `want_x` is the column it keeps.
    pub(in crate::core::docs) fn editor_place(row: usize, col: usize, want_x: usize) -> Msg {
        Msg::Editor(editor::Msg::Place { row, col, want_x })
    }

    /// The selection starts at `at` (a selection by rows).
    pub(in crate::core::docs) fn editor_anchor(at: (usize, usize)) -> Msg {
        Msg::Editor(editor::Msg::Anchor(at))
    }

    /// A shared action of the rich editors: copy, cut, bold, italic, underline, delete a word, a
    /// move in the line (TEXT-4, TEXT-5, TEXT-6).
    pub(in crate::core::docs) fn editor_rich(action: &'static str) -> Msg {
        Msg::Editor(editor::Msg::Rich(action))
    }

    /// Text that goes in at the cursor: a paste, an output, a field.
    pub(in crate::core::docs) fn editor_type_str(text: String) -> Msg {
        Msg::Editor(editor::Msg::TypeStr(text))
    }

    /// The mode of the active editor (ACTIVE-2).
    pub(in crate::core::docs) fn editor_mode(mode: Mode) -> Msg {
        Msg::Editor(editor::Msg::Mode(mode))
    }

    /// The text changed at the time of the update: the autosave waits for a pause.
    pub(in crate::core::docs) fn editor_touch() -> Msg {
        Msg::Editor(editor::Msg::Touch)
    }

    /// The text, the head or the width of the read view changed: the blocks that changed render
    /// again (DOC-2, DOC-7).
    pub(in crate::core::docs) fn editor_document(change: Box<editor::DocumentChange>) -> Msg {
        Msg::Editor(editor::Msg::Document(change))
    }

    /// Write mode: the document of the read view takes the lines of the editor, with the key, the
    /// width and the limit of the change; its `src` is empty (DOC-7).
    pub(in crate::core::docs) fn editor_written(change: Box<editor::DocumentChange>) -> Msg {
        Msg::Editor(editor::Msg::Written(change))
    }

    /// Write mode: the live block follows the cursor line, which shows as source or not (DOC-7).
    pub(in crate::core::docs) fn editor_live(line: (usize, bool)) -> Msg {
        Msg::Editor(editor::Msg::Live(line))
    }

    /// The core asks a source for the annotations of the document of the note pane, with the
    /// places of the structure, a source line and its rows, reserved at once (DOC-20).
    pub(in crate::core::docs) fn editor_ask_annotations(places: Vec<(usize, usize)>) -> Msg {
        Msg::Editor(editor::Msg::AskAnnotations(places))
    }

    /// The comments of documentation of the code file of the note pane, from its language server
    /// (FILES-119, FILES-120).
    pub(in crate::core::docs) fn editor_comments(comments: Box<editor::Comments>) -> Msg {
        Msg::Editor(editor::Msg::Comments(comments))
    }

    /// No document shows: the model keeps no rows (DOC-2).
    pub(in crate::core::docs) fn editor_no_document() -> Msg {
        Msg::Editor(editor::Msg::NoDocument)
    }

    /// Read mode: the note pane holds the open document `path` with `text` (DOC-1).
    pub(in crate::core::docs) fn editor_hold(path: PathBuf, text: String) -> Msg {
        Msg::Editor(editor::Msg::Hold { path, text })
    }

    /// A new note, or the document `path` with `text`, in the editor of the note pane; a large
    /// document asks for the room of its first save (BUDGET-1).
    pub(in crate::core::docs) fn editor_start_new() -> Msg {
        Msg::Editor(editor::Msg::StartNew)
    }

    /// The message `StartOn` of the editor.
    pub(in crate::core::docs) fn editor_start_on(text: String, path: PathBuf) -> Msg {
        Msg::Editor(editor::Msg::StartOn { text, path })
    }

    /// Write mode on the text that the note pane holds, in its editor (DOC-1, BUDGET-1); a large
    /// document asks for the room of its first save.
    pub(in crate::core::docs) fn editor_start_held() -> Msg {
        Msg::Editor(editor::Msg::StartHeld)
    }

    /// The text is on disk in `path` since the time of the update.
    pub(in crate::core::docs) fn editor_saved(path: PathBuf) -> Msg {
        Msg::Editor(editor::Msg::Saved { path })
    }

    /// The text as it goes to disk: the history keeps it as saved, and shares it; `whole`: the text
    /// is the text of the editor (BUDGET-1).
    pub(in crate::core::docs) fn editor_flush(text: text_shared::Shared, whole: bool) -> Msg {
        Msg::Editor(editor::Msg::Flush { text, whole })
    }

    /// The document `path` changed outside: the editor that writes it takes the change.
    pub(in crate::core::docs) fn editor_external(path: PathBuf, text: String) -> Msg {
        Msg::Editor(editor::Msg::External { path, text })
    }

    /// The question before the undo of an external change opens or closes (UNDO-12).
    pub(in crate::core::docs) fn editor_asks_external(on: bool) -> Msg {
        Msg::Editor(editor::Msg::AsksExternal(on))
    }

    /// A step that waited for the save before it (UNDO-12, UNDO-16): the undo of a change from
    /// outside asks first; another undo or a redo goes on.
    pub(in crate::core::docs) fn editor_after_write(after_write: AfterWrite) -> Msg {
        Msg::Editor(editor::Msg::AfterWrite(after_write))
    }

    /// A file opens in the note pane: the editor in front ends write mode after a save (DOC-12).
    pub(in crate::core::docs) fn editor_leave() -> Msg {
        Msg::Editor(editor::Msg::Leave)
    }

    /// The user quits: the editor in front saves when it is in write mode (WRITE-7, S76-9).
    pub(in crate::core::docs) fn editor_save_writing() -> Msg {
        Msg::Editor(editor::Msg::SaveWriting)
    }

    /// A job of the agent reads the document: the editor in front saves its typed text first
    /// (WORK-13).
    pub(in crate::core::docs) fn editor_save_dirty() -> Msg {
        Msg::Editor(editor::Msg::SaveDirty)
    }

    /// The chat opens beside the note pane: read mode stays read mode, and a float in front keeps
    /// the keys (CLAUDE-26, FLOAT-3, FLOAT-10).
    pub(in crate::core::docs) fn editor_behind() -> Msg {
        Msg::Editor(editor::Msg::Behind)
    }

    /// A place opens in the note pane, or its tab changes: the editor in front ends write mode as
    /// `done` ends it (NAV-2, TABS-11, TABS-16).
    pub(in crate::core::docs) fn editor_finish() -> Msg {
        Msg::Editor(editor::Msg::Finish)
    }

    /// The external change stays (UNDO-12).
    pub(in crate::core::docs) fn editor_keep_external() -> Msg {
        Msg::Editor(editor::Msg::KeepExternal)
    }

    /// The float opens at the time of the update, or closes (FLOAT-1, FLOAT-3).
    pub(in crate::core::docs) fn editor_open_float(error: Option<String>) -> Msg {
        Msg::Editor(editor::Msg::OpenFloat { error })
    }

    /// The message `CloseFloat` of the editor.
    pub(in crate::core::docs) fn editor_close_float() -> Msg {
        Msg::Editor(editor::Msg::CloseFloat)
    }

    /// The float stands over this area of the screen (FLOAT-8).
    pub(in crate::core::docs) fn editor_float_rect(rect: Rect) -> Msg {
        Msg::Editor(editor::Msg::FloatRect(rect))
    }

    /// The cursor to line `row`, char `col`, kept in the text (the read cursor goes over).
    pub(in crate::core::docs) fn editor_cursor(row: usize, col: usize) -> Msg {
        Msg::Editor(editor::Msg::Cursor { row, col })
    }

    /// Line `row` is `text` now (a task box that toggles).
    pub(in crate::core::docs) fn editor_line(row: usize, text: String) -> Msg {
        Msg::Editor(editor::Msg::Line { row, text })
    }

    /// The text with a new title line: the cursor and the selection stay on their chars
    /// (FLOAT-18, FLOAT-20); the history stays, the next save takes it (UNDO-16).
    pub(in crate::core::docs) fn editor_retitle(text: String) -> Msg {
        Msg::Editor(editor::Msg::Retitle(text))
    }

    /// Write mode begins on the document `rel`, the one that the editor holds: the editor asks for
    /// its stored history, which comes back as `Resume` (UNDO-4, UNDO-6). The editor does not check
    /// `rel`: the sender names the document of the editor.
    pub(in crate::core::docs) fn editor_resume_log(rel: String) -> Msg {
        Msg::Editor(editor::Msg::ResumeLog { rel })
    }

    /// A save: the editor makes the text that goes to disk, and gives it (BUDGET-1).
    pub(in crate::core::docs) fn editor_save_text() -> Msg {
        Msg::Editor(editor::Msg::SaveText)
    }

    /// The user writes a new note in the note pane, as `write` does where no note shows: the
    /// parent starts write mode on an empty text. A step of a test with no key (decision
    /// D3 of #188).
    pub(in crate::core::docs) fn editor_write_new() -> Msg {
        Msg::Editor(editor::Msg::WriteNew)
    }

    /// The write of `path` failed: the text stays, marked as not saved (WRITE-3).
    pub(in crate::core::docs) fn editor_not_written(path: PathBuf) -> Msg {
        Msg::Editor(editor::Msg::NotWritten(path))
    }

    /// Write mode starts on a document: no save yet in this run of the editor.
    pub(in crate::core::docs) fn editor_not_saved() -> Msg {
        Msg::Editor(editor::Msg::NotSaved)
    }

    /// `c` or `x` on the selection: it is copied, and cut (PANES-37).
    pub(in crate::core::docs) fn editor_selected(cut: bool) -> Msg {
        Msg::Editor(editor::Msg::Selected { cut })
    }
}
