//! The commands of a backup `name~~` that waits (WRITE-19, WRITE-23, WRITE-26 to WRITE-29): the
//! runtime reads and changes the file and its backup under the lock of the file; the core
//! decides (ADR 0028).
use std::path::Path;

use super::perform::Context;
use crate::atomic::Locked;
use crate::core::conflicts::{Cmd, Found, Side, Version, Versions};
use crate::core::app::{BaseHash, Msg};

/// A command of a child of the docs group: of the backups, or the question of the tabs of a session
/// (`tab_whose`).
pub(super) fn docs(context: &Context, command: crate::core::docs::Cmd) -> Vec<Msg> {
    match command {
        crate::core::docs::Cmd::Conflicts(r) => reconcile(context, r),
        crate::core::docs::Cmd::Tabs { session, ask: crate::core::tabs::Cmd::Whose { ticket, files } } => vec![super::tab_whose::perform(session, ticket, files, context.global_ignore)],
    }
}

pub(super) fn reconcile(context: &Context, r: Cmd) -> Vec<Msg> {
    let path = context.real(r.path().clone());
    let failed = |error: std::io::Error| Found::Failed(error.to_string());
    let found = match r {
        // The backup of a write of a second zendo that runs now is no backup that waits.
        Cmd::Look { .. } => crate::atomic::try_lock(&context.locks, &path).map_or_else(failed, |locked| locked.map_or(Found::Busy, |locked| found(&locked))),
        Cmd::Keep { text, .. } => crate::atomic::lock(&context.locks, &path).map_or_else(failed, |locked| keep(&locked, &text)),
        Cmd::Choose { keep, file, backup, .. } => crate::atomic::lock(&context.locks, &path).map_or_else(failed, |locked| choose(&locked, keep, (file, backup))),
    };
    vec![told(path, shrink(found, context.large))]
}

/// The answer of a command of a backup, which the root gives to the backups through the docs group
/// (COMP-6).
fn told(path: std::path::PathBuf, found: Found) -> Msg {
    Msg::Docs(crate::core::docs::News::Backup { path, found })
}

/// The answer as the core gets it: a version larger than `large`, the budget of the windows of a
/// document, goes as its bytes and their hash, never as its text, which the core would hold and
/// compare on the loop (DOC-27, BUDGET-1, A6W-110). A choice names the same hash (WRITE-29).
pub(super) fn shrink(found: Found, large: u64) -> Found {
    let Found::Both(Versions { file, backup }) = found else { return found };
    let small = |version: Version| match version {
        Version::Text(text) if text.len() as u64 > large => Version::Large { len: text.len() as u64, hash: BaseHash::of(&text) },
        version => version,
    };
    Found::Both(Versions { file: small(file), backup: small(backup) })
}

/// The two files as they are under the lock: none when no backup is there.
pub(super) fn found(locked: &Locked) -> Found {
    match locked.versions() {
        Ok((_, None)) => Found::None,
        Ok((file, backup)) => Found::Both(Versions { file: Version::of(file), backup: Version::of(backup) }),
        Err(error) => Found::Failed(error.to_string()),
    }
}

/// The text of zendo goes into a new backup, and the file keeps what it holds (WRITE-19); a
/// backup that is there stays, and the answer tells it.
fn keep(locked: &Locked, text: &str) -> Found {
    if let told @ (Found::Both(_) | Found::Failed(_)) = found(locked) {
        return told;
    }
    match locked.keep_beside(text.as_bytes()) {
        Ok(()) => found(locked),
        Err(error) => Found::Failed(error.to_string()),
    }
}

/// The choice of the user goes to the disk while both files hold what the question showed;
/// else neither changes, and the answer tells them again (WRITE-29). With no backup, the choice
/// of the file is done; the choice of the backup is not, and the answer says that none is there
/// (S74-2).
fn choose(locked: &Locked, keep: Side, shown: (Option<BaseHash>, Option<BaseHash>)) -> Found {
    let now = match found(locked) {
        Found::Both(now) => now,
        Found::None if keep == Side::File => return Found::Chosen(Side::File),
        told => return told,
    };
    if (now.file.hash(), now.backup.hash()) != shown {
        return Found::Both(now);
    }
    let done = match keep {
        Side::File => locked.choose_file(),
        Side::Backup => locked.choose_backup(),
    };
    done.map_or_else(|error| Found::Failed(error.to_string()), |()| Found::Chosen(keep))
}

/// A move, a delete or a new file of a file whose backup waits changes neither file: the refusal
/// names the backup and the step, and the core gets the two files, so that the question shows
/// (WRITE-26, WRITE-23, S73-1). None when no backup waits.
pub(super) fn file_op_waits(context: &Context, op: &crate::core::app::FileOp, real: &crate::core::app::FileOp) -> Option<Vec<Msg>> {
    use crate::core::app::{FileOp, Refusal};
    let paths = match real {
        FileOp::Delete { path } | FileOp::Make { path, .. } => vec![path.clone()],
        // The name that a move takes can have a backup with no file too (S73-9).
        FileOp::Move { old, target, .. } => vec![old.clone(), target.clone()],
        FileOp::MakeFolder { .. } => return None,
    };
    let (path, why) = paths.into_iter().find_map(|path| crate::atomic::backup_waits(&path).map(|why| (path, why)))?;
    let mut answers = vec![Msg::FileDone { op: op.clone(), result: Err(Refusal::Failed(why.to_string())) }];
    answers.extend(reconcile(context, Cmd::Look { path }));
    Some(answers)
}

/// The answer to a write of `path` over a backup that waits: the two files (WRITE-26).
pub(super) fn waits(path: &Path, locked: &Locked) -> Option<Msg> {
    let found = shrink(found(locked), crate::text::windows::BUDGET);
    matches!(found, Found::Both(_)).then(|| told(path.to_path_buf(), found))
}

#[cfg(test)]
#[path = "perform_backup_tests.rs"]
mod tests;
