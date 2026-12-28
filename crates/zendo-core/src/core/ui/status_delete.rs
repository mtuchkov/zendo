//! The words of the questions of a delete and of an undo in the line of the status bar
//! (FILES-126, FILES-127, FILES-133, FILES-135, FILES-139 to FILES-142).
use crate::core::shared::file_prompt::FilePrompt;
use crate::core::shared::{FolderCount, Keep, Undo, trash};
use std::path::Path;
use std::time::Instant;

/// The badge and the words of a question of a delete or an undo, for the repository `root`; none
/// for a question with a field.
pub(super) fn words(prompt: &FilePrompt, root: &Path) -> Option<(&'static str, String)> {
    Some(match prompt {
        FilePrompt::Delete { rel, keep } => {
            ("DELETE", format!("delete {}? {}", name(rel), why(*keep)))
        }
        FilePrompt::DeleteFolder { rel, keep } => (
            "DELETE",
            format!("delete the folder {}/? {}", name(rel), why(*keep)),
        ),
        FilePrompt::DeleteAll {
            rel,
            count,
            keep,
            changed,
            ..
        } => {
            let (badge, ask) = ask(&name(rel), count.as_ref(), *changed);
            let why = count.map(|_| why(Some(*keep))).unwrap_or_default();
            (badge, format!("{ask}{why}"))
        }
        FilePrompt::Undo(undo) => ("UNDO", undo_words(undo, root)),
        _ => return None,
    })
}

/// Why the trash cannot keep the item of a delete, before the user answers; nothing while the
/// runtime looks, or when the trash keeps it (FILES-139 to FILES-142).
fn why(keep: Option<Keep>) -> String {
    let why = match keep {
        None | Some(Keep::Trash) => return String::new(),
        Some(Keep::Outside) => "it is outside the folder you trusted".to_string(),
        Some(Keep::OtherDisk) => "it cannot be kept for undo on this disk".to_string(),
        Some(Keep::TooLarge) => format!("it is too large to keep (over {})", trash::item_words()),
    };
    format!("{why}: this delete cannot be undone. ")
}

/// The question of an undo, which names what goes back (FILES-135).
fn undo_words(undo: &Undo, root: &Path) -> String {
    match undo {
        Undo::Deleted { path, .. } => format!("restore {}? ", name(path)),
        Undo::Moved {
            old,
            target,
            renamed: true,
        } => format!("rename {} back to {}? ", name(target), name(old)),
        Undo::Moved { old, target, .. } => {
            let folder = old.parent().unwrap_or(root);
            let folder = folder.strip_prefix(root).unwrap_or(folder).display();
            let folder = Some(folder.to_string()).filter(|f| !f.is_empty());
            let folder = folder.unwrap_or_else(|| ".".to_string());
            format!("move {} back to {folder}/? ", name(target))
        }
        Undo::Made { path, .. } => format!("remove the new {}? ", name(path)),
        Undo::MadeFolder { path } => format!("remove the new {}/? ", name(path)),
    }
}

/// The keys of a question of a delete or an undo: the key of yes shows when it counts: from
/// `ready` on in the second question of a folder (FILES-133), and once the runtime found whether
/// the trash keeps the item (FILES-139).
pub(super) fn prompt_keys(prompt: &FilePrompt, (yes, no): (&str, &str), now: Instant) -> String {
    match prompt {
        FilePrompt::DeleteAll { ready, .. } => keys(yes, no, *ready, now),
        FilePrompt::Delete { keep: None, .. } | FilePrompt::DeleteFolder { keep: None, .. } => {
            no.to_string()
        }
        _ => format!("{yes} / {no}"),
    }
}

/// The name of a file or a folder for a question: the user knows where it is.
fn name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The badge and the question of the second question of the delete of the folder `name`: the
/// count of what it holds, or the wait for the count; `changed`: the folder changed since the last
/// count, and the question counts it again (FILES-130).
pub(super) fn ask(
    name: &str,
    count: Option<&FolderCount>,
    changed: bool,
) -> (&'static str, String) {
    let since = if changed {
        " changed since the question and"
    } else {
        ""
    };
    let Some(count) = count else {
        return match changed {
            true => (
                "DELETE",
                format!("{name}/ changed since the question: counting again… "),
            ),
            false => ("DELETE", format!("counting what {name}/ holds… ")),
        };
    };
    let folders = match count.folders {
        0 => String::new(),
        n => format!(" and {}", many(n, "folder")),
    };
    let hidden = match count.hidden {
        0 => String::new(),
        n => format!(", {n} not shown in the tree"),
    };
    let files = many(count.files, "file");
    let ask = format!("{name}/{since} holds {files}{folders}{hidden}: delete all? ");
    ("DELETE ALL", ask)
}

/// The keys of the second question, as the keymap names `yes` and `no`: `yes` shows only from
/// `ready` on, when it counts (FILES-133).
pub(super) fn keys(yes: &str, no: &str, ready: Option<Instant>, now: Instant) -> String {
    match ready {
        Some(ready) if now >= ready => format!("{yes} / {no}"),
        _ => no.to_string(),
    }
}

/// `n` of `word`: `1 file`, `2 files`.
fn many(n: usize, word: &str) -> String {
    match n {
        1 => format!("1 {word}"),
        n => format!("{n} {word}s"),
    }
}

#[cfg(test)]
#[path = "status_delete_tests.rs"]
mod tests;
