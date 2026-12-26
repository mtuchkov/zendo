//! The plain data of the commands of the editor and of the news that the runtime answers
//! (BUDGET-1, DOC-19 to DOC-24, COMP-6): the room for the text of a save, and the answer of a
//! source of annotations, and the asks for the highlight of the code that an editor shows, and
//! what the editor tells its parent. The runtime does the work; the editor decides. No model lives
//! here.
use crate::core::shared::Ticket;
use crate::text::decor::Ask;
use crate::text::editor::{DateFormat, DateKey};
use crate::text::loglet::Loglet;
use crate::text::markdown::{Annotation, Mark};
use crate::text::shared as text_shared;
use std::ops::{Deref, Range};
use std::path::PathBuf;
use std::vec;

/// The answer of a source of annotations: of the document `path`, to the ask `ticket`, for the text
/// of the version `version` (DOC-24).
#[derive(Clone, Debug)]
pub struct Annotated {
    pub path: PathBuf,
    pub ticket: Ticket,
    pub version: u64,
    pub annotations: Vec<Annotation>,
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

/// The comments of documentation of the code file `path` from its language server: their lines in
/// the version `version` of the text that the server read, or none, which clears them, and the
/// rows of the view from the top that must be current (DOC-10, FILES-119, FILES-120).
#[derive(Clone, Debug)]
pub struct Comments {
    pub path: PathBuf,
    pub version: Option<u64>,
    pub lines: Vec<Range<usize>>,
    pub rows: Range<usize>,
}

/// The stamp of the text of read mode, and whether it is the text that the editor of the note pane
/// holds, which the change then reads from that editor (DOC-1); `plain`: the text is larger than
/// the budget of the windows of a document, and shows as plain rows, as code does: no markdown
/// work in the size of the text (A6W-121).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Body {
    pub stamp: u64,
    pub held: bool,
    pub plain: bool,
}

/// A new text, head or width of the document of the read view; write mode takes the text of the
/// editor, and its `src` is empty.
#[derive(Clone, Debug)]
pub struct Change {
    pub key: u64,
    pub path: PathBuf,
    pub src: Vec<(String, Mark)>,
    /// The stamp of the text of read mode, when the sender knows it: with the stamp of the text of
    /// before and no `src`, the change is a new head or width of that text, and no line is compared
    /// or copied (BUDGET-1).
    pub body: Option<Body>,
    pub width: usize,
    pub head: Vec<String>,
    /// The rows from the top that must be current: the screen and the margin, a screen above it
    /// too; an edit renders up to their end; none for all of them (DOC-10, DOC-25).
    pub limit: Option<Range<usize>>,
    /// Write mode: the source line of the cursor, and whether it shows as source; the model renders
    /// its block live (DOC-7). None in read mode.
    pub live: Option<(usize, bool)>,
}

/// The asks for the highlight of the code of the window of an editor (DOC-3, ASYNC-4), which the
/// root sends with the asks of the other views of a frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeAsks(pub Vec<Ask>);

impl Deref for CodeAsks {
    type Target = [Ask];

    fn deref(&self) -> &[Ask] {
        &self.0
    }
}

impl IntoIterator for CodeAsks {
    type Item = Ask;
    type IntoIter = vec::IntoIter<Ask>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// What the editor tells its parent: its parent gives it on to the root, which does the copy,
/// the save and the end of write mode (COMP-3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// The text changed.
    Edited,
    /// Copy the text to the clipboard (TEXT-4).
    Copy(String),
    /// The action is no shared edit: the parent may do it.
    Unused,
    /// The history of the document and the text that it ends with.
    History {
        log: Loglet,
        text: text_shared::Shared,
    },
    /// The editor asks for the stored history of the document `rel`.
    ResumeLog { rel: String },
    /// The text of a save and whether it is whole, as `Editor::saved_text` makes it.
    SaveText((text_shared::Shared, bool)),
    /// Save the editor (WRITE-2); write a new note.
    Save,
    /// Save the editor in front, and end its write mode: a file opens (DOC-12).
    Leave,
    /// The float in front keeps the keys and the focus of the screen behind it (FLOAT-3,
    /// FLOAT-10).
    KeepsKeys,
    /// End write mode as `done` ends it: the save, the front matter, the read cursor (TABS-16).
    Finish,
    /// Start write mode with a new note.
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

/// A key that the editor takes as text (TEXT-15, TEXT-16, TEXT-17): a key with no action typed
/// `c`, in prose or in code, in a text `width` chars wide, with the format of the dates of the
/// machine; or a key while the date selector is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// A key with no action typed `c`. In prose, `//` at the start of a word becomes the date of
    /// the update in the format `dates`, and a line longer than `width` breaks at a word; code only
    /// wraps (TEXT-15). The editor knows by the file of its text whether it is prose.
    Char {
        c: char,
        width: usize,
        dates: DateFormat,
    },
    /// A key while the date selector is on (TEXT-16, TEXT-17).
    Date(DateKey),
}
