//! The plain data of a question about a file in the status bar that the screen draws: delete,
//! rename, move, new file or folder, with the field that the user types in. The library of the
//! docs group decides; no model lives here.
use crate::text::field::Field;
use std::path::PathBuf;

/// A question about a file, in the status bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilePrompt {
    /// Delete this file? `y` deletes it.
    Delete(PathBuf),
    /// Delete this folder? `y` deletes it while it is empty (FILES-126, FILES-127).
    DeleteFolder(PathBuf),
    /// The new name of this file, as the user types it.
    Rename(PathBuf, Field),
    /// The folder to move this file to, from the repository root, as the user types it.
    Move(PathBuf, Field),
    /// The path of a new file, from the repository root.
    NewFile(Field),
    /// The path of a new folder, from the repository root.
    NewFolder(Field),
}

impl FilePrompt {
    /// The text field of the question, when it has one.
    pub fn field(&self) -> Option<&Field> {
        match self {
            FilePrompt::Delete(_) | FilePrompt::DeleteFolder(_) => None,
            FilePrompt::Rename(_, t)
            | FilePrompt::Move(_, t)
            | FilePrompt::NewFile(t)
            | FilePrompt::NewFolder(t) => Some(t),
        }
    }

    /// The text field of the question to type in, when it has one.
    pub fn field_mut(&mut self) -> Option<&mut Field> {
        match self {
            FilePrompt::Delete(_) | FilePrompt::DeleteFolder(_) => None,
            FilePrompt::Rename(_, t)
            | FilePrompt::Move(_, t)
            | FilePrompt::NewFile(t)
            | FilePrompt::NewFolder(t) => Some(t),
        }
    }
}
