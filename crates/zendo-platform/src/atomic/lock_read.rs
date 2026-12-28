//! The bytes of a file of a read of zendo: at most a number of them, and the read of a file whose
//! lock a second zendo holds too long (FAIL-1, S71-23).
use super::{Path, ReadStep, fs, io};
use std::fs::File;

/// The bytes of the file `path`, at most `most` (FAIL-1).
pub(super) fn read_up_to(path: &Path, most: u64) -> io::Result<Vec<u8>> {
    if most == u64::MAX {
        fs::read(path)
    } else {
        up_to(File::open(path)?, most)
    }
}

/// The bytes of `reader`, at most `most`: a reader that gives more fails with `FileTooLarge`, also
/// one that never ends, as a file of the system whose size says 0, so that the read ends (FAIL-1).
pub(super) fn up_to(reader: impl io::Read, most: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    io::Read::read_to_end(
        &mut io::Read::take(reader, most.saturating_add(1)),
        &mut bytes,
    )?;
    if bytes.len() as u64 > most {
        return Err(io::Error::new(
            io::ErrorKind::FileTooLarge,
            format!("it gives more than {most} bytes"),
        ));
    }
    Ok(bytes)
}

/// The read of a file whose lock a second zendo holds too long: the bytes count only when no
/// backup is beside the file before and after the read, the file is not empty, and a second read
/// gives the same bytes. A write of zendo makes its backup before it changes the file and removes
/// it after, and a new file of a write is empty until its text comes, so the read did not meet a
/// write halfway; else it fails, and the caller keeps the text that it knows (S71-23).
pub(super) fn unlocked_read(
    path: &Path,
    backup: &Path,
    between: &dyn Fn(ReadStep),
    most: u64,
) -> io::Result<Vec<u8>> {
    // Any name counts here, also a link to no file: the question is whether a write may be
    // halfway, not whether a backup waits (`holds_backup`), and a wrong yes only makes the read
    // busy.
    let halfway = || fs::symlink_metadata(backup).is_ok();
    let busy = || {
        io::Error::new(
            io::ErrorKind::WouldBlock,
            format!(
                "{}: a second zendo writes it now: read it again later",
                super::super::name(path)
            ),
        )
    };
    if halfway() {
        return Err(busy());
    }
    let first = read_up_to(path, most)?;
    between(ReadStep::Unlocked);
    // An empty file under a held lock is a new file that a write makes: it has no backup.
    if first.is_empty() || halfway() || read_up_to(path, most)? != first {
        return Err(busy());
    }
    Ok(first)
}
