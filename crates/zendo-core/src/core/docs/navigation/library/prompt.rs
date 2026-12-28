//! A question about a file, in the status bar: delete, rename, move, new file or folder. The
//! question follows a move of the tree.
use super::Library;
use crate::core::shared::At;
pub use crate::core::shared::file_prompt::FilePrompt;
use crate::text::field::Field;
use std::path::{Path, PathBuf};

/// The tree moved `old` to `new`, both from the root of the repository: the file of the
/// question follows, and its name while the user has not changed it; a typed path follows
/// only through a moved folder above it, since a new name equal to the moved path names the
/// place that the move frees; each cursor stays at its place, and `undo` takes the follow back
/// (B4B-281, B4B-310, B4B-311, B4B-321, B4B-322).
pub(super) fn moved(prompt: &mut FilePrompt, old: &Path, new: &Path) {
    let follow = |path: &Path| {
        path.strip_prefix(old).ok().map(|rest| {
            if rest.as_os_str().is_empty() {
                new.to_path_buf()
            } else {
                new.join(rest)
            }
        })
    };
    if let FilePrompt::Rename(rel, name) = prompt
        && rel == old
        && rel
            .file_name()
            .is_some_and(|n| n.to_string_lossy() == name.text())
    {
        // The name keeps the column of its cursor (B4B-321).
        let at = name.cursor();
        name.replace_at(&new.file_name().unwrap_or_default().to_string_lossy(), at);
    }
    if let FilePrompt::Delete { rel, .. }
    | FilePrompt::DeleteFolder { rel, .. }
    | FilePrompt::DeleteAll { rel, .. }
    | FilePrompt::Rename(rel, _)
    | FilePrompt::Move(rel, _) = prompt
        && let Some(to) = follow(rel)
    {
        *rel = to;
    }
    let (old, new) = (old.display().to_string(), new.display().to_string());
    match prompt {
        // The folder that the file goes to is there: it follows also as a whole.
        FilePrompt::Move(_, text) => follow_text(text, (&old, &new), true),
        FilePrompt::NewFile(text) | FilePrompt::NewFolder(text) => {
            follow_text(text, (&old, &new), false)
        }
        FilePrompt::Delete { .. }
        | FilePrompt::DeleteFolder { .. }
        | FilePrompt::DeleteAll { .. }
        | FilePrompt::Undo(_)
        | FilePrompt::Rename(..) => {}
    }
}

/// The typed path of `text` that starts with the moved path `old` starts with `new` now: also the
/// whole path with `whole`, else only a path inside it. The cursor keeps its place after the moved
/// part, or its column inside it, at most the end of the new part (B4B-311).
fn follow_text(text: &mut Field, (old, new): (&str, &str), whole: bool) {
    let Some(rest) = text.text().strip_prefix(old) else {
        return;
    };
    if !(rest.starts_with('/') || whole && rest.is_empty()) {
        return;
    }
    let (moved, cursor) = (old.chars().count(), text.cursor());
    let at = if cursor >= moved {
        cursor + new.chars().count() - moved
    } else {
        cursor.min(new.chars().count())
    };
    // The follow is one change of the field, which `undo` takes back (UNDO-1, B4B-322).
    text.replace_at(&format!("{new}{rest}"), at);
}

impl Library {
    /// The operation of the last question waits for the move of `path`: the question opens again
    /// with its text, and its line says why (B4B-245, B4B-261); the second question of the delete
    /// of a folder waits 2 s again from `at` on before a `y` counts (FILES-133).
    pub(super) fn ask_again(&mut self, path: PathBuf, at: At) {
        self.prompt = self.prompt.take().or_else(|| self.prompt_asked.take());
        self.wait_again(at);
        self.prompt_why = self.prompt.clone().map(|prompt| (prompt, path));
    }

    /// The tree moved `old` to `new`: the paths of the open question follow (B4B-281); a question
    /// of the delete of a moved folder counts it again under its new name.
    pub(super) fn prompt_moved(&mut self, old: &Path, new: &Path) -> Option<super::Out> {
        let was = match &self.prompt {
            Some(FilePrompt::DeleteAll { rel, .. }) => Some(rel.clone()),
            _ => None,
        };
        let prompt = self.prompt.iter_mut();
        prompt.for_each(|prompt| moved(prompt, old, new));
        self.count_moved(was)
    }
}
