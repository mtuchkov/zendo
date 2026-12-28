//! The plain data of a question about a file in the status bar that the screen draws: delete,
//! rename, move, new file or folder, with the field that the user types in. The library of the
//! docs group decides; no model lives here.
use crate::core::shared::FolderCount;
use crate::text::field::Field;
use std::path::PathBuf;
use std::time::Instant;

/// A question about a file, in the status bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilePrompt {
    /// Delete this file? `y` deletes it.
    Delete(PathBuf),
    /// Delete this folder? `y` goes on to the count of what it holds (FILES-126, FILES-127).
    DeleteFolder(PathBuf),
    /// Delete this folder with all that it holds? While `count` is none the runtime counts it;
    /// `y` answers from `ready` on (FILES-127, FILES-133).
    DeleteAll {
        rel: PathBuf,
        count: Option<FolderCount>,
        ready: Option<Instant>,
    },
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
            FilePrompt::Delete(_) | FilePrompt::DeleteFolder(_) | FilePrompt::DeleteAll { .. } => {
                None
            }
            FilePrompt::Rename(_, t)
            | FilePrompt::Move(_, t)
            | FilePrompt::NewFile(t)
            | FilePrompt::NewFolder(t) => Some(t),
        }
    }

    /// The text field of the question to type in, when it has one.
    pub fn field_mut(&mut self) -> Option<&mut Field> {
        match self {
            FilePrompt::Delete(_) | FilePrompt::DeleteFolder(_) | FilePrompt::DeleteAll { .. } => {
                None
            }
            FilePrompt::Rename(_, t)
            | FilePrompt::Move(_, t)
            | FilePrompt::NewFile(t)
            | FilePrompt::NewFolder(t) => Some(t),
        }
    }
}
