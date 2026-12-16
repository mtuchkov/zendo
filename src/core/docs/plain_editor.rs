//! The messages of the editor that a test sends, in plain data: a request of a test, not a fact
//! of the runtime (CORE-3, issue #188). The texts and the paths that only the core gives the editor
//! have no plain form: a held text, a change from outside, the start of write mode on a text, the
//! text of a save, a rebase, the version that the user takes, and the news of the runtime. So a
//! test does not make the editor write a text that the core did not decide.
use crate::core::editor::{DocumentChange, Mode, Msg, read};

/// A message of the editor that a test sends, as a key or a click sends it: each variant is the
/// one of `editor::Msg` with its name, but `ReadMode`, which is `Mode(Mode::Read)`.
#[derive(Debug)]
pub enum EditorPlain {
    Anchor((usize, usize)),
    AskAnnotations(Vec<(usize, usize)>),
    AsksExternal(bool),
    OpenFloat {
        error: Option<String>,
    },
    CloseFloat,
    Cursor {
        row: usize,
        col: usize,
    },
    Document(Box<DocumentChange>),
    EndSay,
    Line {
        row: usize,
        text: String,
    },
    /// Read mode: a test starts write mode only with a key or with `WriteNew`.
    ReadMode,
    Read(read::PlainMsg),
    Retitle(String),
    Save,
    TypeStr(String),
    WriteNew,
}

impl TryFrom<Msg> for EditorPlain {
    /// A message that a test does not send comes back.
    type Error = Msg;

    fn try_from(msg: Msg) -> Result<Self, Msg> {
        Ok(match msg {
            Msg::Anchor(at) => EditorPlain::Anchor(at),
            Msg::AskAnnotations(reserve) => EditorPlain::AskAnnotations(reserve),
            Msg::AsksExternal(open) => EditorPlain::AsksExternal(open),
            Msg::OpenFloat { error } => EditorPlain::OpenFloat { error },
            Msg::CloseFloat => EditorPlain::CloseFloat,
            Msg::Cursor { row, col } => EditorPlain::Cursor { row, col },
            Msg::Document(change) => EditorPlain::Document(change),
            Msg::EndSay => EditorPlain::EndSay,
            Msg::Line { row, text } => EditorPlain::Line { row, text },
            Msg::Mode(Mode::Read) => EditorPlain::ReadMode,
            Msg::Read(msg) => EditorPlain::Read(*msg),
            Msg::Retitle(title) => EditorPlain::Retitle(title),
            Msg::Save => EditorPlain::Save,
            Msg::TypeStr(text) => EditorPlain::TypeStr(text),
            Msg::WriteNew => EditorPlain::WriteNew,
            other => return Err(other),
        })
    }
}

impl EditorPlain {
    /// The message of the child that it names.
    pub(super) fn into_msg(self) -> Msg {
        match self {
            EditorPlain::Anchor(at) => Msg::Anchor(at),
            EditorPlain::AskAnnotations(reserve) => Msg::AskAnnotations(reserve),
            EditorPlain::AsksExternal(open) => Msg::AsksExternal(open),
            EditorPlain::OpenFloat { error } => Msg::OpenFloat { error },
            EditorPlain::CloseFloat => Msg::CloseFloat,
            EditorPlain::Cursor { row, col } => Msg::Cursor { row, col },
            EditorPlain::Document(change) => Msg::Document(change),
            EditorPlain::EndSay => Msg::EndSay,
            EditorPlain::Line { row, text } => Msg::Line { row, text },
            EditorPlain::ReadMode => Msg::Mode(Mode::Read),
            EditorPlain::Read(msg) => Msg::Read(Box::new(msg)),
            EditorPlain::Retitle(title) => Msg::Retitle(title),
            EditorPlain::Save => Msg::Save,
            EditorPlain::TypeStr(text) => Msg::TypeStr(text),
            EditorPlain::WriteNew => Msg::WriteNew,
        }
    }
}
