//! A question about a file, in the status bar: delete, rename, move, new file or folder.
use crate::text::field::Field;
use std::path::PathBuf;

/// A question about a file, in the status bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FilePrompt {
    /// Delete this file? `y` deletes it.
    Delete(PathBuf),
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
            FilePrompt::Delete(_) => None,
            FilePrompt::Rename(_, t) | FilePrompt::Move(_, t) | FilePrompt::NewFile(t) | FilePrompt::NewFolder(t) => Some(t),
        }
    }

    /// The tree moved `old` to `new`, both from the root of the repository: a path of the question
    /// in it follows, the file and the typed path (B4B-281).
    pub(super) fn moved(&mut self, old: &std::path::Path, new: &std::path::Path) {
        let follow = |path: &std::path::Path| path.strip_prefix(old).ok().map(|rest| if rest.as_os_str().is_empty() { new.to_path_buf() } else { new.join(rest) });
        if let FilePrompt::Delete(rel) | FilePrompt::Rename(rel, _) | FilePrompt::Move(rel, _) = self
            && let Some(to) = follow(rel)
        {
            *rel = to;
        }
        if let FilePrompt::Move(_, text) | FilePrompt::NewFile(text) | FilePrompt::NewFolder(text) = self
            && let Some(to) = follow(std::path::Path::new(text.text()))
        {
            let end = if text.text().ends_with('/') { "/" } else { "" };
            text.set(&format!("{}{end}", to.display()));
        }
    }

    pub(super) fn field_mut(&mut self) -> Option<&mut Field> {
        match self {
            FilePrompt::Delete(_) => None,
            FilePrompt::Rename(_, t) | FilePrompt::Move(_, t) | FilePrompt::NewFile(t) | FilePrompt::NewFolder(t) => Some(t),
        }
    }
}
