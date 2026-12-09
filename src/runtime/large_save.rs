//! The save of a large document (A6b, the user 2026-12-09), off the loop: the write of the notes
//! (`perform_files::under_lock`) with the base of a large document. Under the lock of the file
//! (WRITE-17), and while no backup waits (WRITE-26), the save reads the whole file, checks that it
//! is still the file that the windows indexed, applies the edits to it and writes it in place with
//! its backup `name~~` (ADR 0029, WRITE-8). The file and the edited text are both in memory only
//! during the save.
//!
//! The base is the scan of the file: the file must have the bytes of its stamp and the sum of each
//! block (A6W-22); else nothing is written, and the save answers a conflict. The times of the stamp
//! are not compared: as for a note, a file whose bytes did not change is no change from outside
//! (WRITE-10). A file that grew since the scan is a change too: the edits are over its old lines.
use std::borrow::Cow;
use std::io;
use std::path::Path;

use super::block_sum::Sum;
use super::perform_files::{Over, not_utf8, under_lock};
use crate::atomic::Step;
use crate::core::app::Msg;
use crate::core::docs::large::Check;
use crate::text::windows::Edits;

/// What a save did.
#[derive(Debug)]
pub enum Saved {
    /// The file holds the edited text.
    Written,
    /// The file is not the file that the windows indexed, or is gone: nothing is written.
    Changed,
    /// A backup `name~~` waits for the choice of the user: nothing is written (WRITE-26); the
    /// message tells the two files.
    Waits(Box<Msg>),
}

/// Saves `edits` over the file `path`, under its lock in `locks`, if the file is still the file of
/// the scan that `base` names: `base.first` is 0, and `base.sums` has the sum of each block.
pub fn save(locks: &Path, path: &Path, base: &Check, edits: &Edits) -> io::Result<Saved> {
    save_with(locks, path, base, edits, &crate::atomic::disk)
}

/// As `save`, with the steps of the write on `disk`: a test stops the write halfway.
pub(super) fn save_with(locks: &Path, path: &Path, base: &Check, edits: &Edits, disk: &dyn Fn(Step) -> io::Result<()>) -> io::Result<Saved> {
    let over = under_lock(locks, path, disk, |old| {
        let Some(old) = old.filter(|old| is_base(base, old)) else { return Ok(Err(())) };
        // A file that is not UTF-8 text keeps its bytes, as a note does (FAIL-5).
        if std::str::from_utf8(old).is_err() {
            return Err(not_utf8());
        }
        let text = edits.apply(old).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "the edits are not over the lines of the file"))?;
        Ok(Ok(Cow::Owned(text)))
    })?;
    Ok(match over {
        None => Saved::Written,
        Some(Over::Disk(())) => Saved::Changed,
        Some(Over::Waits(told)) => Saved::Waits(told),
    })
}

/// Whether `bytes` are the bytes of the scan of `base`: as many as its stamp says, and the sum of
/// each block, from the first one.
fn is_base(base: &Check, bytes: &[u8]) -> bool {
    let Ok(block) = usize::try_from(base.block.max(1)) else { return false };
    base.first == 0 && bytes.len() as u64 == base.stamp.len && bytes.chunks(block).map(Sum::of).eq(base.sums.iter().copied())
}

#[cfg(test)]
#[path = "large_save_tests.rs"]
mod tests;
