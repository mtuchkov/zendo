//! The save of a large document (A6b, the user 2026-12-09), off the loop: the write of the notes
//! (`write_locked::under_lock`) with the base of a large document. Under the lock of the file
//! (WRITE-17), and while no backup waits (WRITE-26), the save reads the whole file, checks that it
//! is still the file that the edits are over, applies the edits to it and writes it in place with
//! its backup `name~~` (ADR 0029, WRITE-8). The file and the edited text are both in memory only
//! during the save.
//!
//! The base is the scan that the draft keeps (A6W-102): the file must have the bytes of its stamp
//! and the sum of each block, all of them (A6W-22, A6W-101). The times of the stamp are not
//! compared: as for a note, a file whose bytes did not change is no change from outside
//! (WRITE-10). A file with other bytes goes as the core named in the command (`large_change`): a
//! merge over the copy of the base, or the append rule (DOC-38, DOC-43). A save that writes puts
//! the same bytes into the next copy of the base (DOC-37).
//!
//! A backup that waits is told with the two paths, the bytes of each file and the hash of its
//! bytes, which a choice of the user names (WRITE-29): a hash read as a stream, and never the text
//! of either file, which the core would hold and compare on the loop (DOC-27, BUDGET-1, A6W-100).
use crate::core::shared::large_draft;
use std::borrow::Cow;
use std::fs::File;
use std::path::Path;
use std::{io, str};

use super::large_base;
use super::large_change::{Change, over_change};
use super::perform_files::not_utf8;
use crate::atomic;
use crate::atomic::Step;
use crate::core::app::BaseHash;
pub use crate::core::shared::large_doc::{Sized, Waiting};
pub use crate::core::shared::large_draft::Saved;
use crate::core::shared::large_draft::{Base, Copy, Draft};
use crate::runtime::docs::block_sum::Sum;
use crate::runtime::docs::write_locked::{Over, under_lock};

/// Saves the edits of `draft` over the file `path`, under its lock in `locks`, if the file still
/// has the bytes of the base of the draft; else as `copy` lets it (DOC-38, DOC-43).
pub fn save(locks: &Path, path: &Path, draft: &Draft, copy: Option<Copy>) -> io::Result<Saved> {
    save_with(locks, path, (draft, copy), &atomic::disk)
}

/// As `save`, with the steps of the write on `disk`: a test stops the write halfway.
pub(in crate::runtime) fn save_with(
    locks: &Path,
    path: &Path,
    (draft, copy): (&Draft, Option<Copy>),
    disk: &dyn Fn(Step) -> io::Result<()>,
) -> io::Result<Saved> {
    let mut wrote: Option<(Vec<u8>, bool)> = None;
    let slot = &mut wrote;
    let over = under_lock(
        locks,
        path,
        disk,
        |_| waiting(path),
        move |locked, old| {
            let Some(now) = old else {
                return Ok(Err(None));
            };
            let made = if is_base(draft.base(), now) {
                (applied(draft, now)?, false)
            } else {
                match over_change(locks, draft, copy, now)? {
                    Change::Merged(text) => (text, true),
                    Change::Beside(text) => {
                        locked.keep_beside(&text)?;
                        return waiting(path).map(Err);
                    }
                    Change::Conflict => return Ok(Err(None)),
                }
            };
            Ok(Ok(Cow::Borrowed(slot.insert(made).0.as_slice())))
        },
    )?;
    Ok(match over {
        None => {
            let (text, merged) = wrote.unwrap_or_default();
            // A renewal that fails costs only the copy: the file holds the edits (DOC-40).
            let renewed = copy.map(|copy| large_base::renew(locks, copy, &text));
            let mut written = written(&text, draft.base().block(), matches!(renewed, Some(Ok(()))));
            written.copy_failed = renewed.and_then(Result::err).map(|error| error.to_string());
            if merged {
                Saved::Merged(written)
            } else {
                Saved::Written(written)
            }
        }
        Some(Over::Disk(None)) => Saved::Changed,
        Some(Over::Disk(Some(kept))) => Saved::Kept(kept),
        Some(Over::Waits(waiting)) => Saved::Waits(waiting),
    })
}

/// The edits of `draft` over `old`, the bytes of its base. A file that is not UTF-8 text keeps its
/// bytes, as a note does (FAIL-5).
pub(super) fn applied(draft: &Draft, old: &[u8]) -> io::Result<Vec<u8>> {
    if str::from_utf8(old).is_err() {
        return Err(not_utf8());
    }
    draft.edits().apply(old).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "the edits are not over the lines of the file",
        )
    })
}

/// The bytes `text` that a save writes, as a scan with blocks of `block` bytes sees them (A6W-132).
fn written(text: &[u8], block: u64, copied: bool) -> large_draft::Written {
    let size = usize::try_from(block.max(1)).unwrap_or(usize::MAX);
    large_draft::Written {
        len: text.len() as u64,
        block,
        sums: text.chunks(size).map(Sum::of).collect(),
        copied,
        copy_failed: None,
    }
}

/// The backup of `path` that waits, with the bytes and the hash of the two files; none when no
/// backup is there. The look takes no text into memory. A look at `name~~` that fails is no backup
/// that waits here: the read under the lock then stops in `no_backup` with the error of the look.
pub(super) fn waiting(path: &Path) -> io::Result<Option<Waiting>> {
    if atomic::backup_waits(path).is_none() {
        return Ok(None);
    }
    let backup = atomic::backup_for(path);
    Ok(Some(Waiting {
        path: path.to_path_buf(),
        file: sized(path)?,
        kept: sized(&backup)?,
        backup,
    }))
}

/// The bytes of the file `path` and the hash of them, read as a stream; none when it is not there.
fn sized(path: &Path) -> io::Result<Option<Sized>> {
    use sha2::Digest;
    let mut file = match File::open(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        file => file?,
    };
    let mut hasher = sha2::Sha256::new();
    let len = io::copy(&mut file, &mut hasher)?;
    Ok(Some(Sized {
        len,
        hash: BaseHash::Hash(hasher.finalize().into()),
    }))
}

/// Whether `bytes` are the bytes of `base`: as many as its stamp says, and the sum of each block,
/// from the first one to the last; a base with fewer or more sums than the blocks of the bytes is
/// not their base (A6W-101).
pub(super) fn is_base(base: &Base, bytes: &[u8]) -> bool {
    let Ok(block) = usize::try_from(base.block().max(1)) else {
        return false;
    };
    bytes.len() as u64 == base.stamp().len
        && bytes
            .chunks(block)
            .map(Sum::of)
            .eq(base.sums().iter().copied())
}

#[cfg(test)]
#[path = "large_save_tests.rs"]
mod tests;
