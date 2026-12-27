//! A question from the chat input, which the root, the side chats and the forks carry until it
//! goes to the agent (COMP-2): data that each component may name.
use std::path::PathBuf;

/// A question from the chat input: as the transcript shows it, and as it goes to the agent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Question {
    pub shown: String,
    pub text: String,
    /// The file that the question is about, in place of the open document (SPEC-1).
    pub doc: Option<PathBuf>,
    /// The open document goes with the question: the user selected the chat tool `open document`
    /// in the input where the question was written (TOOLS-3).
    pub with_doc: bool,
}
