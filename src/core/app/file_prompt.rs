//! A question about a file, in the status bar: delete, rename, move, new file or folder.
use crate::text::field::Field;
use std::path::{Path, PathBuf};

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

    /// The tree moved `old` to `new`, both from the root of the repository: the file of the
    /// question follows, and its name while the user has not changed it; a typed path follows
    /// only through a moved folder above it, since a new name equal to the moved path names the
    /// place that the move frees; the cursor stays at its place in the typed text (B4B-281,
    /// B4B-310, B4B-311).
    pub(super) fn moved(&mut self, old: &Path, new: &Path) {
        let follow = |path: &Path| path.strip_prefix(old).ok().map(|rest| if rest.as_os_str().is_empty() { new.to_path_buf() } else { new.join(rest) });
        if let FilePrompt::Rename(rel, name) = self
            && rel == old
            && rel.file_name().is_some_and(|n| n.to_string_lossy() == name.text())
        {
            name.set(&new.file_name().unwrap_or_default().to_string_lossy());
        }
        if let FilePrompt::Delete(rel) | FilePrompt::Rename(rel, _) | FilePrompt::Move(rel, _) = self
            && let Some(to) = follow(rel)
        {
            *rel = to;
        }
        let (old, new) = (old.display().to_string(), new.display().to_string());
        match self {
            // The folder that the file goes to is there: it follows also as a whole.
            FilePrompt::Move(_, text) => follow_text(text, (&old, &new), true),
            FilePrompt::NewFile(text) | FilePrompt::NewFolder(text) => follow_text(text, (&old, &new), false),
            FilePrompt::Delete(_) | FilePrompt::Rename(..) => {}
        }
    }

    pub(super) fn field_mut(&mut self) -> Option<&mut Field> {
        match self {
            FilePrompt::Delete(_) => None,
            FilePrompt::Rename(_, t) | FilePrompt::Move(_, t) | FilePrompt::NewFile(t) | FilePrompt::NewFolder(t) => Some(t),
        }
    }
}

/// The typed path of `text` that starts with the moved path `old` starts with `new` now: also the
/// whole path with `whole`, else only a path inside it. The cursor keeps its place after the moved
/// part, or its column before it (B4B-311).
fn follow_text(text: &mut Field, (old, new): (&str, &str), whole: bool) {
    let Some(rest) = text.text().strip_prefix(old) else { return };
    if !(rest.starts_with('/') || whole && rest.is_empty()) {
        return;
    }
    let (moved, cursor) = (old.chars().count(), text.cursor());
    let at = if cursor >= moved { cursor + new.chars().count() - moved } else { cursor.min(new.chars().count()) };
    let text_now = format!("{new}{rest}");
    set_at(text, &text_now, at);
}

/// The field holds `text` with the cursor at the char `at`: the moves `home` and `right` of
/// `[textbox]` take it there, so the field keeps no key of its own for it.
fn set_at(field: &mut Field, text: &str, at: usize) {
    field.set(text);
    let Ok(key) = crate::keys::Key::parse("home") else { return };
    let any = ratatui::crossterm::event::KeyEvent::new(key.code, ratatui::crossterm::event::KeyModifiers::NONE);
    drop(field.key(Some("home"), &any));
    (0..at).for_each(|_| drop(field.key(Some("right"), &any)));
}
