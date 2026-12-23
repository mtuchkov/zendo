//! The messages of the editor that a test sends, in plain data: a request of a test, not a fact
//! of the runtime (CORE-3, issue #188). A text or a line that the editor saves, and a path, have
//! no plain form: a held text, a change from outside, the start of write mode on a text, a typed
//! text, a title, a line of a task box, the text of a save, a rebase, the version that the user
//! takes, the open of the float, the question of an undo, and the news of the runtime. So a test
//! does not make the editor write a text that the core did not decide: it types the text with the
//! keys, in write mode, as the user does. Two messages that only the core composes keep a plain
//! form, as they change only what the read view shows and write nothing: the render of rows of the
//! read view (`Document`, as a page down asks for it) and the ask of annotations (`AskAnnotations`,
//! as the fit asks for it).
use crate::core::docs::editor::{DocumentChange, Mode, Msg, read};

/// A message of the editor that a test sends, as a key or a click sends it, or as the core asks
/// the read view (`Document`, `AskAnnotations`; `LibraryPlain::KeepAsIs` is the third message that
/// the core composes): each variant is the one of `editor::Msg` with its name, but `ReadMode`, which
/// is `Mode(Mode::Read)`.
#[derive(Debug)]
pub enum EditorPlain {
    Anchor((usize, usize)),
    AskAnnotations(Vec<(usize, usize)>),
    CloseFloat,
    Cursor {
        row: usize,
        col: usize,
    },
    Document(Box<DocumentChange>),
    EndSay,
    /// Read mode: a test starts write mode only with a key or with `WriteNew`.
    ReadMode,
    Read(read::PlainMsg),
    Save,
    WriteNew,
}

impl TryFrom<Msg> for EditorPlain {
    /// A message that a test does not send comes back.
    type Error = Msg;

    fn try_from(msg: Msg) -> Result<Self, Msg> {
        Ok(match msg {
            Msg::Anchor(at) => EditorPlain::Anchor(at),
            Msg::AskAnnotations(reserve) => EditorPlain::AskAnnotations(reserve),
            Msg::CloseFloat => EditorPlain::CloseFloat,
            Msg::Cursor { row, col } => EditorPlain::Cursor { row, col },
            Msg::Document(change) => EditorPlain::Document(change),
            Msg::EndSay => EditorPlain::EndSay,
            Msg::Mode(Mode::Read) => EditorPlain::ReadMode,
            Msg::Read(msg) => EditorPlain::Read(*msg),
            Msg::Save => EditorPlain::Save,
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
            EditorPlain::CloseFloat => Msg::CloseFloat,
            EditorPlain::Cursor { row, col } => Msg::Cursor { row, col },
            EditorPlain::Document(change) => Msg::Document(change),
            EditorPlain::EndSay => Msg::EndSay,
            EditorPlain::ReadMode => Msg::Mode(Mode::Read),
            EditorPlain::Read(msg) => Msg::Read(Box::new(msg)),
            EditorPlain::Save => Msg::Save,
            EditorPlain::WriteNew => Msg::WriteNew,
        }
    }
}
