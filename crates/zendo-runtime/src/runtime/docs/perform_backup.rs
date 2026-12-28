//! The commands of a backup `name~~` that waits (WRITE-19, WRITE-23, WRITE-26 to WRITE-29): the
//! runtime reads and changes the file and its backup under the lock of the file; the core
//! decides (ADR 0028).
use crate::core::shared::writes_io;
use std::path::Path;

use crate::atomic;
use crate::atomic::Locked;
use crate::core::app;
use crate::core::app::BaseHash;
use crate::core::shared::backup::{Found, Side, Version, Versions};
use crate::core::shared::backup_io::{Cmd, News};
use crate::runtime::machine::perform_settings;
use crate::runtime::perform::Context;
use std::io;

/// Does one command of the backups and answers with the news of the backups only, which the
/// dispatch of `perform` gives to the docs group (ADR 0043, COMP-6). The type is the check: a
/// function of the backups cannot answer with a message of the docs group, as the runtime still
/// answered the old owner of the backups in #284; this does not compile:
///
/// ```compile_fail,E0308
/// use std::path::PathBuf;
/// use zendo_core::core::docs;
/// use zendo_core::core::shared::{backup_io, writes_io};
///
/// fn reconcile(path: PathBuf) -> backup_io::News {
///     docs::News::from(writes_io::News::Waits { path })
/// }
/// ```
///
/// The same message is an answer of the docs group, and the news of the backups is the answer of
/// the backups:
///
/// ```
/// use std::path::PathBuf;
/// use zendo_core::core::docs;
/// use zendo_core::core::shared::backup::Found;
/// use zendo_core::core::shared::{backup_io, writes_io};
///
/// fn docs_group(path: PathBuf) -> docs::News {
///     docs::News::from(writes_io::News::Waits { path })
/// }
///
/// fn reconcile(path: PathBuf) -> backup_io::News {
///     let found = Found::None;
///     backup_io::News::Found { path, found }
/// }
/// # let _ = (docs_group(PathBuf::new()), reconcile(PathBuf::new()));
/// ```
pub(in crate::runtime) fn reconcile(context: &Context, r: Cmd) -> News {
    let failed = |error: io::Error| Found::Failed(error.to_string());
    let (path, found) = match r {
        // The backup of a write of a second zendo that runs now is no backup that waits.
        Cmd::Look { path } => {
            let path = context.real(path);
            let found = atomic::try_lock(&context.locks, &path).map_or_else(failed, |locked| {
                locked.map_or(Found::Busy, |locked| found(&locked))
            });
            (path, found)
        }
        Cmd::Keep { path, text } => {
            let path = context.real(path);
            let found = atomic::lock(&context.locks, &path)
                .map_or_else(failed, |locked| keep(&locked, &text));
            (path, found)
        }
        Cmd::Choose {
            path,
            keep,
            file,
            backup,
        } => {
            let path = context.real(path);
            let found = atomic::lock(&context.locks, &path)
                .map_or_else(failed, |locked| choose(&locked, keep, (file, backup)));
            (path, found)
        }
        // The question to the light model goes to it beside the files, as the other questions to
        // it do.
        Cmd::Explain {
            api,
            ticket,
            prompt,
        } => return perform_settings::explained(&api, ticket, &prompt),
    };
    News::Found {
        path,
        found: shrink(found, context.large),
    }
}

/// The answer as the core gets it: a version larger than `large`, the budget of the windows of a
/// document, goes as its bytes and their hash, never as its text, which the core would hold and
/// compare on the loop (DOC-27, BUDGET-1, A6W-110). A choice names the same hash (WRITE-29).
pub(in crate::runtime) fn shrink(found: Found, large: u64) -> Found {
    let Found::Both(Versions { file, backup }) = found else {
        return found;
    };
    let small = |version: Version| match version {
        Version::Text(text) if text.len() as u64 > large => Version::Large {
            len: text.len() as u64,
            hash: BaseHash::of(&text),
        },
        version => version,
    };
    Found::Both(Versions {
        file: small(file),
        backup: small(backup),
    })
}

/// The two files as they are under the lock: none when no backup is there.
pub(in crate::runtime) fn found(locked: &Locked) -> Found {
    match locked.versions() {
        Ok((_, None)) => Found::None,
        Ok((file, backup)) => Found::Both(Versions {
            file: Version::of(file),
            backup: Version::of(backup),
        }),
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
    done.map_or_else(
        |error| Found::Failed(error.to_string()),
        |()| Found::Chosen(keep),
    )
}

/// A move, a delete or a new file of a file whose backup waits changes neither file: the refusal
/// names the backup, the step and the path, whose look the core asks for (WRITE-26, WRITE-23,
/// S73-1, COMP-6). None when no backup waits.
pub(in crate::runtime) fn file_op_waits(real: &app::FileOp) -> Option<app::Refusal> {
    use crate::core::app::{FileOp, Refusal};
    let paths = match real {
        FileOp::Delete { path, .. } | FileOp::Make { path, .. } | FileOp::Unmake { path, .. } => {
            vec![path.clone()]
        }
        // The place that an undo takes back can have a backup with no file (S73-9).
        FileOp::Restore { path, .. } => vec![path.clone()],
        // The name that a move takes can have a backup with no file too (S73-9).
        FileOp::Move { old, target, .. } => vec![old.clone(), target.clone()],
        // A folder has no backup; the delete of all that a folder holds looks at the backups of
        // its files itself (FILES-129).
        FileOp::MakeFolder { .. }
        | FileOp::DeleteFolder { .. }
        | FileOp::DeleteAll { .. }
        | FileOp::UnmakeFolder { .. } => {
            return None;
        }
    };
    let (path, why) = paths
        .into_iter()
        .find_map(|path| atomic::backup_waits(&path).map(|why| (path, why)))?;
    let why = why.to_string();
    Some(Refusal::Waits { path, why })
}

/// The answer to a write of `path` over a backup that waits, which the writes get: the backups
/// look at the two files themselves (WRITE-26, COMP-6).
pub(in crate::runtime) fn waits(path: &Path, locked: &Locked) -> Option<writes_io::News> {
    let path = path.to_path_buf();
    locked
        .backup_there()
        .then_some(writes_io::News::Waits { path })
}

#[cfg(test)]
#[path = "perform_backup_tests.rs"]
mod tests;
