//! The words of an exit that gave something up: the writes that did not end, the moves that
//! waited, and the texts that are not saved, for the status bar and for the terminal after the
//! exit (FAIL-6, S76-5, S76-38).
use crate::core::app::{App, query, run_settings};
use std::path::PathBuf;

/// What the exit gave up: the writes that run, the moves that wait, or else the change of the
/// command in order that did not end. When the commands in order all ended, a move that went to
/// the runtime is done and only a held move is not. Only a write leaves a backup (S76-38).
pub(in crate::runtime) fn given_up(
    app: &App,
    change: Option<&'static str>,
    moves: Vec<String>,
    unsent: &[PathBuf],
) -> Option<String> {
    // A write that waits for the answer of a move, or that the end of a way out did not send,
    // never went to the runtime: no backup holds its text, which is not saved (B4B-91, B4B-120).
    let held = query::writes_held_by_moves(app);
    let not_sent = |p: &PathBuf| held.iter().any(|(path, _)| path == p) || unsent.contains(p);
    let mut names: Vec<String> = query::writes_running(app)
        .iter()
        .filter(|p| !not_sent(p))
        .map(|p| p.display().to_string())
        .collect();
    names.sort();
    // Each text is named once: the saves of the names of a note wait under one name (B4B-191).
    let once: Vec<_> = held
        .iter()
        .enumerate()
        .filter(|(at, (path, _))| !held[..*at].iter().any(|(earlier, _)| earlier == path))
        .map(|(_, write)| write)
        .collect();
    let mut unsent: Vec<&PathBuf> = unsent
        .iter()
        .filter(|p| !once.iter().any(|(path, _)| path == *p))
        .collect();
    unsent.sort();
    unsent.dedup();
    let mut held: Vec<String> = once
        .iter()
        .map(|(path, (old, new))| {
            format!(
                "the text of {} is not saved: it waited for the move of {} to {}",
                path.display(),
                old.display(),
                new.display()
            )
        })
        .collect();
    held.extend(unsent.iter().map(|path| {
        format!(
            "the text of {} is not saved: zendo ended before its write",
            path.display()
        )
    }));
    let ended = ended_before(names, change, moves);
    match (ended, held.is_empty()) {
        (ended, true) => ended,
        (Some(ended), false) => Some(format!("{ended}; {}", held.join("; "))),
        (None, false) => Some(format!("zendo ended, and {}", held.join("; "))),
    }
}

/// The words of the writes that run, the moves that wait, or else the change of the command in
/// order that did not end.
fn ended_before(
    names: Vec<String>,
    change: Option<&'static str>,
    moves: Vec<String>,
) -> Option<String> {
    let writes = (!names.is_empty()).then(|| format!("the write of {}", names.join(", ")));
    let named: Vec<String> = writes.clone().into_iter().chain(moves).collect();
    let what = if named.is_empty() {
        change?.to_string()
    } else {
        named.join(" and ")
    };
    let backup = writes.is_some() || change == Some("the write of a document");
    let words = if backup {
        ": a file written in place keeps its backup name~~ for the next start"
    } else {
        ""
    };
    Some(format!("zendo ended before {what} ended{words}"))
}

/// The moves that the exit gives up, with their two names: when the commands in order all ended,
/// only a held move (S76-38).
pub(in crate::runtime) fn moves_of(app: &App, change: Option<&'static str>) -> Vec<String> {
    query::moves_waiting(app, change.is_some())
        .into_iter()
        .map(|(old, new)| format!("the move of {} to {}", old.display(), new.display()))
        .collect()
}

/// The words of the exit `words` with the settings of the run that an answer of the question at the
/// quit did not keep: the setting, and the error that names the file (KEEP-9).
pub(in crate::runtime) fn with_settings(app: &App, words: Option<String>) -> Option<String> {
    let kept = run_settings::not_kept(app);
    if kept.is_empty() {
        return words;
    }
    let kept = kept.join("; ");
    Some(match words {
        Some(words) => format!("{words}; {kept}"),
        None => format!("zendo ended, and {kept}"),
    })
}

/// What a way out gave up, and the texts whose write failed or that a backup stopped, which are
/// not saved (FAIL-2, B4B-40, B4B-60).
pub(in crate::runtime) fn way_out_words(
    app: &App,
    change: Option<&'static str>,
    moves: Vec<String>,
    unsent: &[PathBuf],
) -> Option<String> {
    let names = |paths: Vec<PathBuf>| {
        let mut names: Vec<String> = paths
            .iter()
            .map(|path| path.display().to_string())
            .collect();
        names.sort();
        (!names.is_empty()).then(|| names.join(", "))
    };
    let failed = names(query::writes_failed(app));
    // Each text that a backup stopped waits for the choice of a version (WRITE-26, B4B-81).
    let stopped = names(query::texts_in_no_file(app));
    let not_saved: Vec<String> = [
        failed.map(|f| format!("the write of {f} failed: its text is not saved")),
        stopped
            .map(|s| format!("the text of {s} waits for the choice of a version: it is not saved")),
    ]
    .into_iter()
    .flatten()
    .collect();
    let not_saved = (!not_saved.is_empty()).then(|| not_saved.join("; "));
    match (given_up(app, change, moves, unsent), not_saved) {
        (Some(ended), Some(not_saved)) => Some(format!("{ended}; {not_saved}")),
        (ended, not_saved) => {
            ended.or(not_saved.map(|not_saved| format!("zendo ended, and {not_saved}")))
        }
    }
}

#[cfg(test)]
#[path = "exit_words_tests.rs"]
mod tests;
