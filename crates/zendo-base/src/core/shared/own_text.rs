//! The text of a file of zendo itself (UNDO-4): made by the core, or the loglets of the documents,
//! whose text the runtime makes. The loglets share the texts of the documents, so the loop copies
//! no text of a document into the command (BUDGET-1).

use crate::text::loglets::Loglets;

/// What a write of a file of zendo holds.
#[derive(Debug)]
pub enum OwnText {
    Made(String),
    /// The loglets as the model has them: their file is their JSON.
    Logs(Box<Loglets>),
}

impl OwnText {
    /// The text of the file.
    pub fn made(self) -> String {
        match self {
            OwnText::Made(text) => text,
            OwnText::Logs(logs) => logs.text(),
        }
    }
}

impl From<String> for OwnText {
    fn from(text: String) -> Self {
        OwnText::Made(text)
    }
}

impl From<&str> for OwnText {
    fn from(text: &str) -> Self {
        OwnText::Made(text.to_string())
    }
}
