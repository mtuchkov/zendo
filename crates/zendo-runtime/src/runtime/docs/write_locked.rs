//! The write of a document of the user under its lock (WRITE-15, WRITE-17, ADR 0029): the one
//! write path of the notes and of the large documents.
use std::borrow::Cow;
use std::io;
use std::path::Path;

use crate::atomic;
use crate::atomic::{Locked, Step};

/// What a write found in the place of the base: the file that a change from outside left (for a
/// note its text), or a backup that waits for the choice of the user (WRITE-26), as the caller
/// tells it.
pub(in crate::runtime) enum Over<T, W> {
    Disk(T),
    Waits(W),
}

/// Takes the lock of `path`; a backup that waits, which `waits` tells, stops the write before the
/// file is read: a half file is no change from outside, and the write waits for the choice of the
/// user (WRITE-26). Else `next` makes the new bytes of the file from the bytes that it holds now
/// (none when there is no file), or tells why the file is not written over, still under the lock
/// that it gets; the write in place with the backup goes through `disk`.
pub(in crate::runtime) fn under_lock<'b, T, W>(
    locks: &Path,
    path: &Path,
    disk: &dyn Fn(Step) -> io::Result<()>,
    waits: impl FnOnce(&Locked) -> io::Result<Option<W>>,
    next: impl FnOnce(&Locked, Option<&[u8]>) -> io::Result<Result<Cow<'b, [u8]>, T>>,
) -> io::Result<Option<Over<T, W>>> {
    let locked = atomic::lock(locks, path)?;
    if let Some(told) = waits(&locked)? {
        return Ok(Some(Over::Waits(told)));
    }
    let old = locked.read()?;
    match next(&locked, old.as_deref())? {
        Ok(bytes) => locked
            .write_with(old.as_deref(), &bytes, disk)
            .map(|()| None),
        Err(disk) => Ok(Some(Over::Disk(disk))),
    }
}
