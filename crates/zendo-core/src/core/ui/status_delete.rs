//! The words of the delete of a folder in the line of the status bar (FILES-126, FILES-127,
//! FILES-133).
use crate::core::shared::FolderCount;
use std::time::Instant;

/// The badge and the question of the second question of the delete of the folder `name`: the
/// count of what it holds, or the wait for the count.
pub(super) fn ask(name: &str, count: Option<&FolderCount>) -> (&'static str, String) {
    let Some(count) = count else {
        return ("DELETE", format!("counting what {name}/ holds… "));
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
    let ask = format!("{name}/ holds {files}{folders}{hidden}: delete all? ");
    ("DELETE ALL", ask)
}

/// The keys of the second question: `yes` shows only from `ready` on, when it counts (FILES-133).
pub(super) fn keys(yes: &str, ready: Option<Instant>, now: Instant) -> String {
    match ready {
        Some(ready) if now >= ready => format!("{yes} / n"),
        _ => "n".to_string(),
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
