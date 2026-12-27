//! What a write of a document is built on (WRITE-13): the text that the model knows under it. The
//! base that the runtime checks before the write (WRITE-10) is `core::shared::BaseHash`.
use crate::text::shared::Shared;

/// What a write is built on (WRITE-13, WRITE-2): the text of the file, none for no file; with
/// `queued`, that text is the body of the write before it, which still waits or runs. `new`: the
/// text is of a new note whose write failed, which still has no file, so its write goes to a free
/// name (S76-18).
#[derive(Debug, PartialEq, Eq)]
pub struct Base {
    pub text: Option<Shared>,
    pub queued: bool,
    pub new: bool,
}
