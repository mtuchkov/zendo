//! The plain data of the commands of the editor and of the news that the runtime answers
//! (BUDGET-1, DOC-19 to DOC-24, COMP-6): the room for the text of a save, and the answer of a
//! source of annotations. The runtime does the work; the editor decides. No model lives here.
use crate::core::shared::Ticket;
use crate::text::markdown::Annotation;
use std::path::PathBuf;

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
