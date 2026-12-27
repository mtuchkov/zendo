//! The model of the new note in a float (FLOAT-1 to FLOAT-15): a second editor in write mode,
//! with a draft and a reader of its own.
use super::{Draft, Reader};
use chrono::Local;
use ratatui::layout::Rect;

/// The new note in a float.
pub struct Float {
    /// When the user opened the float: the date under the title (FLOAT-7).
    pub opened: chrono::DateTime<Local>,
    /// The area of the float in the last frame, for the mouse.
    pub rect: Rect,
    /// The error that turned the notes off: the float shows it in place of the note and saves
    /// nothing (PROFILE-16).
    pub error: Option<String>,
    /// The text of the new note, and its reader.
    pub(in crate::core) draft: Draft,
    pub(in crate::core) reader: Reader,
    /// The blocks of its text in write mode, with the live block (DOC-7).
    pub(in crate::core) document: Option<super::Document>,
}

impl Float {
    /// A float with a new note, opened at `opened`: an empty title line, the cursor on the first
    /// line of the body (FLOAT-17).
    pub(in crate::core) fn new(opened: chrono::DateTime<Local>, error: Option<String>) -> Self {
        let (draft, reader) = (Draft::new_note(), Reader::default());
        Self {
            opened,
            rect: Rect::default(),
            error,
            draft,
            reader,
            document: None,
        }
    }
}
