//! The save of a large document (A6b, the user 2026-12-09), off the loop: the write of the notes
//! (`write_locked::under_lock`) with the base of a large document. Under the lock of the file
//! (WRITE-17), and while no backup waits (WRITE-26), the save reads the whole file, checks that it
//! is still the file that the edits are over, applies the edits to it and writes it in place with
//! its backup `name~~` (ADR 0029, WRITE-8). The file and the edited text are both in memory only
//! during the save.
//!
//! The base is the scan that the draft keeps (A6W-102): the file must have the bytes of its stamp
//! and the sum of each block, all of them (A6W-22, A6W-101); else nothing is written, and the save
//! answers a conflict. The times of the stamp are not compared: as for a note, a file whose bytes
//! did not change is no change from outside (WRITE-10). A file that grew since the scan is a change
//! too: the edits are over its old lines.
//!
//! A backup that waits is told with the two paths, the bytes of each file and the hash of its
//! bytes, which a choice of the user names (WRITE-29): a hash read as a stream, and never the text
//! of either file, which the core would hold and compare on the loop (DOC-27, BUDGET-1, A6W-100).
use std::borrow::Cow;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use super::block_sum::Sum;
use super::perform_files::not_utf8;
use super::write_locked::{Over, under_lock};
use crate::atomic::Step;
use crate::core::app::BaseHash;
use crate::core::docs::large::{Base, Draft};

/// What a save did.
#[derive(Debug)]
pub enum Saved {
    /// The file holds the edited text.
    Written,
    /// The file is not the file that the edits are over, or is gone: nothing is written.
    Changed,
    /// A backup `name~~` waits for the choice of the user: nothing is written (WRITE-26).
    Waits(Waiting),
}

/// A backup that stops a save, without the text of the two files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub path: PathBuf,
    pub backup: PathBuf,
    /// The file; none when it is not there.
    pub file: Option<Sized>,
    /// The backup; none when it does not read as a file.
    pub kept: Option<Sized>,
}

/// One of the two files of a backup that waits: its bytes, and the hash of its bytes, the hash that
/// a choice of the user names (`Reconcile::Choose`, WRITE-29).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sized {
    pub len: u64,
    pub hash: BaseHash,
}

/// Saves the edits of `draft` over the file `path`, under its lock in `locks`, if the file still
/// has the bytes of the base of the draft.
pub fn save(locks: &Path, path: &Path, draft: &Draft) -> io::Result<Saved> {
    save_with(locks, path, draft, &crate::atomic::disk)
}

/// As `save`, with the steps of the write on `disk`: a test stops the write halfway.
pub(super) fn save_with(locks: &Path, path: &Path, draft: &Draft, disk: &dyn Fn(Step) -> io::Result<()>) -> io::Result<Saved> {
    let over = under_lock(locks, path, disk, |_| waiting(path), |old| {
        let Some(old) = old.filter(|old| is_base(draft.base(), old)) else { return Ok(Err(())) };
        // A file that is not UTF-8 text keeps its bytes, as a note does (FAIL-5).
        if std::str::from_utf8(old).is_err() {
            return Err(not_utf8());
        }
        let text = draft.edits().apply(old).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "the edits are not over the lines of the file"))?;
        Ok(Ok(Cow::Owned(text)))
    })?;
    Ok(match over {
        None => Saved::Written,
        Some(Over::Disk(())) => Saved::Changed,
        Some(Over::Waits(waiting)) => Saved::Waits(waiting),
    })
}

/// The backup of `path` that waits, with the bytes and the hash of the two files; none when no
/// backup is there. The look takes no text into memory.
fn waiting(path: &Path) -> io::Result<Option<Waiting>> {
    if crate::atomic::backup_waits(path).is_none() {
        return Ok(None);
    }
    let backup = crate::atomic::backup_for(path);
    Ok(Some(Waiting { path: path.to_path_buf(), file: sized(path)?, kept: sized(&backup)?, backup }))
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
    Ok(Some(Sized { len, hash: BaseHash::Hash(hasher.finalize().into()) }))
}

/// Whether `bytes` are the bytes of `base`: as many as its stamp says, and the sum of each block,
/// from the first one to the last; a base with fewer or more sums than the blocks of the bytes is
/// not their base (A6W-101).
fn is_base(base: &Base, bytes: &[u8]) -> bool {
    let Ok(block) = usize::try_from(base.block().max(1)) else { return false };
    bytes.len() as u64 == base.stamp().len && bytes.chunks(block).map(Sum::of).eq(base.sums().iter().copied())
}

#[cfg(test)]
#[path = "large_save_tests.rs"]
mod tests;
