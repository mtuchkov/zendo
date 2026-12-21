//! The editor of the note pane and of the float as a component (COMP-1, COMP-4; docs/zendo/write.md,
//! TEXT-1 to TEXT-6, TEXT-15): the keys that type, break lines, delete and move in the line, and
//! the shared rich edits. The model is the writer; the active editor takes the edit (ACTIVE-2).
//! The parent maps the keys, moves by the rows of the view, pastes, undoes with the history of
//! the document, and copies to the clipboard (COMP-7).
mod edits;
use edits::{retitle, rich};
use crate::text::{edit, markdown, shared as text_shared};
use crate::text::loglet::Loglet;
use ratatui::layout::Rect;
use std::iter;
use std::path::PathBuf;
use crate::core::shared::At;
mod float;
mod geometry;
pub use geometry::{Annotated, Body as DocumentBody, Change as DocumentChange, Column, Comments, Document, Flags, Geometry, LineRows, Moved, Texts};
pub use crate::text::markdown::Annotation;
mod kinds;
pub mod read;
mod reader;
mod reader_place;
mod screen;
mod writer;
pub use float::Float;
pub use kinds::{Mode, Say};
pub use reader::{Pos, Reader, TextPlace};
pub use screen::Screen;
pub use writer::{Draft, Pass, Seen, Writer};
use crate::text::editor::{DateFormat, DateKey, Editor};

/// A message of the editor.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A key with no action typed `c`. In prose, `//` at the start of a word becomes the date of the
    /// update and a line longer than `width` breaks at a word; code only wraps (TEXT-15).
    Type { c: char, prose: bool, width: usize, dates: DateFormat },
    /// A new line: prose goes on with the list and closes a fence; code keeps the indent.
    Newline { prose: bool },
    Backspace,
    Delete,
    /// The cursor one char left or right; the selection goes.
    Left,
    Right,
    Indent,
    /// The selection goes, before a move by the rows of the view.
    Unselect,
    /// The cursor `delta` lines up or down in a text `width` chars wide, where the view has no
    /// rows for it.
    Vertical { delta: isize, width: usize },
    /// The cursor goes to a char of a row of the view; `want_x` is the column it keeps.
    Place { row: usize, col: usize, want_x: usize },
    /// The selection starts at `at` (a selection by rows).
    Anchor((usize, usize)),
    /// A shared action of the rich editors: copy, cut, bold, italic, underline, delete a word, a
    /// move in the line (TEXT-4, TEXT-5, TEXT-6).
    Rich(&'static str),
    /// Text that goes in at the cursor: a paste, an output, a field.
    TypeStr(String),
    /// The mode of the active editor (ACTIVE-2).
    Mode(Mode),
    /// The text changed at the time of the update: the autosave waits for a pause.
    Touch,
    /// The text, the head or the width of the read view changed: the blocks that changed render
    /// again (DOC-2, DOC-7).
    Document(Box<geometry::Change>),
    /// Write mode: the document of the read view takes the lines of the editor, with the key, the
    /// width and the limit of the change; its `src` is empty (DOC-7).
    Written(Box<geometry::Change>),
    /// Write mode: the live block follows the cursor line, which shows as source or not (DOC-7).
    Live((usize, bool)),
    /// The core asks a source for the annotations of the document of the note pane, with the
    /// places of the structure, a source line and its rows, reserved at once (DOC-20).
    AskAnnotations(Vec<(usize, usize)>),
    /// What the runtime tells the editor, which the parent gives on (COMP-6).
    News(News),
    /// The comments of documentation of the code file of the note pane, from its language server
    /// (FILES-119, FILES-120).
    Comments(Box<Comments>),
    /// No document shows: the model keeps no rows (DOC-2).
    NoDocument,
    /// The blocks of the document `path` that its open made (DOC-9): the rows of the model take
    /// them as they are.
    Blocks { path: PathBuf, kept: Box<markdown::Kept> },
    /// Read mode: the note pane holds the open document `path` with `text` (DOC-1).
    Hold { path: PathBuf, text: String },
    /// Read mode: zendo wrote `text` to `path`; the note pane that holds it takes it.
    Rebase { path: PathBuf, text: text_shared::Shared },
    /// A new note, or the document `path` with `text`, in the editor of the note pane; a large
    /// document asks for the room of its first save (BUDGET-1).
    StartNew,
    StartOn { text: String, path: PathBuf },
    /// Write mode on the text that the note pane holds, in its editor (DOC-1, BUDGET-1); a large
    /// document asks for the room of its first save.
    StartHeld,
    /// The text is on disk in `path` since the time of the update.
    Saved { path: PathBuf },
    /// The text as it goes to disk: the history keeps it as saved, and shares it; `whole`: the text
    /// is the text of the editor (BUDGET-1).
    Flush { text: text_shared::Shared, whole: bool },
    /// The file `old` is `new` now.
    Moved { old: PathBuf, new: PathBuf },
    /// The document `path` changed outside: the editor that writes it takes the change.
    External { path: PathBuf, text: String },
    /// The user chose the version `text` of the document `path` over the text of zendo (WRITE-29).
    Take { path: PathBuf, text: String },
    /// The question before the undo of an external change opens or closes (UNDO-12).
    AsksExternal(bool),
    /// The external change stays (UNDO-12).
    KeepExternal,
    /// The float opens at the time of the update, or closes (FLOAT-1, FLOAT-3).
    OpenFloat { error: Option<String> },
    CloseFloat,
    /// The float stands over this area of the screen (FLOAT-8).
    FloatRect(Rect),
    /// A message for the editor of the screen, the note pane, also while a float is open: the
    /// fit of the screen behind the float sends it (FLOAT-8).
    Screen(Box<Msg>),
    /// The arrow of "say it here" starts, or ends.
    StartSay(Say),
    EndSay,
    /// The cursor to line `row`, char `col`, kept in the text (the read cursor goes over).
    Cursor { row: usize, col: usize },
    /// Line `row` is `text` now (a task box that toggles).
    Line { row: usize, text: String },
    /// The text with a new title line: the cursor and the selection stay on their chars
    /// (FLOAT-18, FLOAT-20); the history stays, the next save takes it (UNDO-16).
    Retitle(String),
    /// The stored history of the document goes on (UNDO-4, UNDO-6, UNDO-15).
    Resume { log: Loglet, text: text_shared::Shared },
    /// The history goes to the store: the editor gives it (UNDO-4).
    History,
    /// Write mode begins on the document `rel`, the one that the editor holds: the editor asks for
    /// its stored history, which comes back as `Resume` (UNDO-4, UNDO-6). The editor does not check
    /// `rel`: the sender names the document of the editor.
    ResumeLog { rel: String },
    /// A save: the editor makes the text that goes to disk, and gives it (BUDGET-1).
    SaveText,
    /// The user saves the editor: the parent writes its text (WRITE-2). A step of a test with no
    /// key (decision D3 of #188).
    Save,
    /// The user writes a new note in the note pane, as `write` does where no note shows: the
    /// parent starts write mode on an empty text. A step of a test with no key (decision
    /// D3 of #188).
    WriteNew,
    /// A message of the read view in plain data, which a test sends across the threads of the
    /// runtime: the read view takes it as the message that it names (CORE-3).
    Read(Box<read::PlainMsg>),
    /// The write of `path` failed: the text stays, marked as not saved (WRITE-3).
    NotWritten(PathBuf),
    /// Write mode starts on a document: no save yet in this run of the editor.
    NotSaved,
    /// `c` or `x` on the selection: it is copied, and cut (PANES-37).
    Selected { cut: bool },
    /// A key while the date selector is on (TEXT-16, TEXT-17).
    Date(DateKey),
}

/// What the runtime tells the editor: the parent gives it on in `Msg::News` (COMP-6).
#[derive(Clone, Debug)]
pub enum News {
    /// Room for the text of the next save, which the runtime made (BUDGET-1).
    Spare(String),
    /// The answer of a source of annotations (DOC-19, DOC-24).
    Annotated(Box<Annotated>),
}

/// A command of the editor, which the parent gives to the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Make room for the text of a save of `bytes` bytes, with its pages, off the loop (BUDGET-1).
    Spare { bytes: usize },
}

/// What the editor tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// The text changed.
    Edited,
    /// Copy the text to the clipboard (TEXT-4).
    Copy(String),
    /// The action is no shared edit: the parent may do it.
    Unused,
    /// The history of the document and the text that it ends with.
    History { log: Loglet, text: text_shared::Shared },
    /// The editor asks for the stored history of the document `rel`.
    ResumeLog { rel: String },
    /// The text of a save and whether it is whole, as `Editor::saved_text` makes it.
    SaveText((text_shared::Shared, bool)),
    /// Save the editor (WRITE-2); write a new note.
    Save,
    WriteNew,
    /// A command for the runtime: the room of a first save.
    Do(Cmd),
    /// The read cursor moved over this many words or chars: they count as work.
    Steps(u32),
    /// A click of the read view was on an annotation: the cursor does not go into it (DOC-22).
    /// `click`: the message of the annotation; none for a place whose content did not come yet
    /// (DOC-23).
    OnAnnotation { click: Option<u64> },
}

/// The active editor of the writer after the message, at the time `at` of the message of the root
/// (MSG-3): a touch takes its instant, a save and a float its local time, a typed date its day.
pub fn update(writer: &mut Writer, msg: Msg, at: At) -> Vec<Out> {
    let msg = match msg {
        Msg::Screen(msg) => return writer.on_screen(|writer| update(writer, *msg, at)),
        Msg::StartOn { .. } | Msg::StartHeld => return start(writer, msg, at),
        Msg::Read(msg) => return read::update(writer, (*msg).into(), at.instant),
        msg => msg,
    };
    let msg = match shared(writer.editor_mut(), msg) {
        Ok(out) => return out,
        Err(msg) => msg,
    };
    let e = writer.editor_mut();
    let edited = match msg {
        Msg::Type { c, prose, width, dates } => {
            e.type_over(c);
            if prose && c == '/' {
                e.slashes_to_date(at.today(), dates);
            }
            if prose {
                e.hard_wrap(width);
            }
            true
        }
        Msg::Newline { prose } => {
            e.enter(prose);
            true
        }
        Msg::Backspace => {
            e.delete_selection_or(Editor::backspace);
            true
        }
        Msg::Delete => {
            e.delete_selection_or(Editor::delete);
            true
        }
        Msg::Left | Msg::Right => {
            e.clear_selection();
            if matches!(msg, Msg::Left) { e.left() } else { e.right() }
            false
        }
        Msg::Indent => {
            e.type_str("  ");
            true
        }
        Msg::Unselect => {
            e.clear_selection();
            false
        }
        Msg::Vertical { delta, width } => {
            e.vertical(delta, width);
            false
        }
        Msg::Place { row, col, want_x } => {
            (e.row, e.col, e.want_x) = (row, col, Some(want_x));
            false
        }
        Msg::Anchor(at) => {
            e.anchor = Some(at);
            false
        }
        Msg::TypeStr(text) => {
            e.type_str(&text);
            true
        }
        other => {
            life(writer, other, at);
            false
        }
    };
    edited.then_some(Out::Edited).into_iter().collect()
}

/// The shared edits of the rich editors, the selection, the date selector and the history: their
/// outs; another message comes back.
fn shared(e: &mut Editor, msg: Msg) -> Result<Vec<Out>, Msg> {
    Ok(match msg {
        Msg::Rich(act) => rich(e, act),
        Msg::Selected { cut } => match edit::selected(e, cut) {
            Some(text) => iter::once(Out::Copy(text)).chain(cut.then_some(Out::Edited)).collect(),
            None => vec![Out::Unused],
        },
        Msg::Date(key) => vec![if edit::date(e, key) { Out::Edited } else { Out::Unused }],
        Msg::History => {
            let (log, text) = e.history();
            vec![Out::History { log, text }]
        }
        Msg::ResumeLog { rel } => vec![Out::ResumeLog { rel }],
        Msg::SaveText => vec![Out::SaveText(e.saved_text())],
        Msg::Save => vec![Out::Save],
        Msg::WriteNew => vec![Out::WriteNew],
        other => return Err(other),
    })
}

/// Write mode starts: a large document asks for the room of its first save, which the runtime
/// makes off the loop (BUDGET-1).
fn start(writer: &mut Writer, msg: Msg, at: At) -> Vec<Out> {
    life(writer, msg, at);
    writer.editor().spare_wanted().map(|bytes| Out::Do(Cmd::Spare { bytes })).into_iter().collect()
}

/// The life of the editors of the writer: the mode, the document, the float, the saves.
fn life(writer: &mut Writer, msg: Msg, at: At) {
    match msg {
        Msg::Mode(mode) => writer.set_mode(mode),
        Msg::Touch => writer.touch(at.instant),
        Msg::Document(change) => writer.change_document(*change),
        Msg::Written(change) => writer.write_document(*change),
        Msg::Live(live) => writer.live_document(live),
        Msg::NoDocument => writer.drop_document(),
        Msg::AskAnnotations(reserve) => writer.ask_annotations(&reserve),
        Msg::News(News::Annotated(answer)) => writer.annotated(*answer),
        Msg::News(News::Spare(room)) => writer.editor_mut().take_spare(room),
        Msg::Comments(comments) => writer.commented(*comments),
        Msg::Blocks { path, kept } => writer.take_blocks(path, *kept),
        Msg::Hold { path, text } => writer.hold(&text, path),
        Msg::Rebase { path, text } => writer.rebase(&text, &path),
        Msg::StartNew => writer.start_new(),
        Msg::StartOn { text, path } => writer.start_on(&text, path),
        Msg::StartHeld => writer.start_held(),
        Msg::Saved { path } => writer.saved(path, at.local),
        Msg::Flush { text, whole } => writer.editor_mut().flush(text, whole),
        Msg::Moved { old, new } => writer.moved(&old, &new),
        Msg::External { path, text } => writer.external(&path, &text),
        Msg::Take { path, text } => writer.take(&path, &text),
        Msg::AsksExternal(on) => writer.set_asks_external(on),
        Msg::KeepExternal => writer.editor_mut().keep_external(),
        Msg::OpenFloat { error } => writer.open_float(Float::new(at.local, error)),
        Msg::CloseFloat => drop(writer.take_float()),
        Msg::FloatRect(rect) => writer.place_float(rect),
        Msg::StartSay(say) => writer.start_say(say),
        Msg::EndSay => writer.end_say(),
        Msg::Cursor { row, col } => {
            let e = writer.editor_mut();
            e.row = row.min(e.lines.len().saturating_sub(1));
            e.col = col.min(e.lines[e.row].chars().count());
        }
        Msg::Line { row, text } => drop(writer.editor_mut().set_line(row, text)),
        Msg::Retitle(new) => retitle(writer.editor_mut(), &new),
        Msg::Resume { log, text } => writer.editor_mut().resume(log, text),
        Msg::NotWritten(path) => writer.not_written(&path),
        Msg::NotSaved => writer.not_saved(),
        _ => {}
    }
}

#[cfg(test)]
#[path = "editor_tests.rs"]
mod tests;
