//! Plain facts about a document of the editor that the root asks for through the docs group: values
//! with names in place of positional tuples, so that two swapped flags fail to build (COMP-2).
use chrono::{DateTime, Local};

/// The state of the save of the text of an editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Save {
    /// The text has a change that no save wrote.
    pub dirty: bool,
    /// The time of the last save of this run.
    pub saved_at: Option<DateTime<Local>>,
    /// The text has a file: a new note has none before its first save.
    pub file: bool,
}

/// The run of code of a source line as the highlight keeps it (LINK-5).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeRun {
    /// The language of the run.
    pub lang: String,
    /// The run highlights each line on its own.
    pub every: bool,
    /// The line in the run.
    pub line: usize,
    /// The hashes of the chunks of the run.
    pub hashes: Vec<u64>,
}
