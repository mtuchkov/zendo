//! What a chat input tells the caller of its message, as plain values (COMP-3): the agent pillar
//! tells it, and the root reads it.
use crate::core::shared::Chip;
use crate::core::shared::agent::Attachment;
use crate::core::shared::agent::Way;
use crate::core::shared::question::Question;
use std::path::PathBuf;

/// What the chat input tells the caller of its message, each as the plain value that the caller
/// needs (COMP-3): the label that a chip got, the text, the next pick, what a key did in the file
/// suggestions, whether the slash commands or the date selector took the key, the question, the
/// message with its chips, the context, the files and images, and the text that a copy takes; and
/// what its edits tell: read the clipboard into the input, add a template, copy a text, send the
/// input, and the cursor goes below the last row.
#[derive(Debug)]
pub enum InputOut {
    Label(String),
    Text(String),
    Pick(usize),
    At(AtKey),
    Slash,
    Question(Question),
    Message(String, Vec<Chip>),
    Context(Option<String>),
    Attach(Vec<Attachment>),
    Copied(String),
    Took,
    Paste,
    Templates,
    Copy(String),
    /// The input goes, sent the way of its action (CLAUDE-72).
    Send(Way),
    /// `up` or `down` brought the message `0` of the history into the input (INTER-14).
    Recalled(String),
    /// `up` or `down` left the message `0` of the history that the input showed (INTER-14).
    Unrecalled(String),
    Below,
}

/// What a key did in the open `@` suggestions of a chat input (CLAUDE-49).
#[derive(Debug, PartialEq)]
pub enum AtKey {
    /// The key is not one of the suggestions.
    Unused,
    Used,
    /// The user took a file, from the root of the repository; true for a template.
    Taken(PathBuf, bool),
}
