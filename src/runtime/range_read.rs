//! The reads of a large document, off the loop (A6b draft): a read reads one byte range of the
//! file and nothing more, a block at a time, and stops between two blocks when the core cancels it
//! (A6W-21). It checks that the file is still the file of the scan: the same stamp before and
//! after the read, also at its path, as many bytes as the range has, and the sum of each whole
//! block that the scan summed (A6W-22); else it answers `Failure::Changed`, and the core scans
//! the file again. A range past the end of the scan is a defect of the plan: `Failure::Past`, with
//! no IO (A6W-23).
use std::fs::{File, Metadata};
use std::io::{Read as _, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;

use super::range_scan::{Sum, scan};
use crate::core::docs::large::{Check, Failure, LargeCmd, LargeMsg, Stamp};

/// The most bytes that one read reads: far more than the ring of a document holds.
pub const MAX_READ: u64 = 256 << 20;

/// Does one command of a large document.
pub fn perform(command: LargeCmd) -> LargeMsg {
    match command {
        LargeCmd::Index { doc, ticket, path, known } => {
            let answer = scan(&path, known.map(|known| *known));
            let grown = matches!(answer, Ok((_, true)));
            LargeMsg::Indexed { doc, ticket, answer: answer.map(|(scan, _)| Box::new(scan)), grown }
        }
        LargeCmd::Read { doc, part, ticket, path, read, check } => {
            let answer = read_range(&path, read.bytes.clone(), &check);
            LargeMsg::Read { doc, part, ticket, read, answer }
        }
    }
}

/// The stamp of a file: its size, its times and its device and inode (A6W-2, A6W-22).
pub fn stamp(metadata: &Metadata) -> Stamp {
    #[cfg(unix)]
    let (changed, file) = {
        use std::os::unix::fs::MetadataExt;
        (Some((metadata.ctime(), metadata.ctime_nsec())), Some((metadata.dev(), metadata.ino())))
    };
    #[cfg(not(unix))]
    let (changed, file) = (None, None);
    Stamp { len: metadata.len(), modified: metadata.modified().ok(), changed, file }
}

pub(super) fn failed(error: &std::io::Error) -> Failure {
    Failure::Failed(error.to_string())
}

/// The stamp of the open file `file` and of the file at `path` are `stamp`.
fn same(file: &File, path: &Path, stamp: &Stamp) -> Result<bool, Failure> {
    let open = file.metadata().map_err(|error| failed(&error))?;
    Ok(self::stamp(&open) == *stamp && std::fs::metadata(path).is_ok_and(|named| self::stamp(&named) == *stamp))
}

/// The bytes `bytes` of the file at `path`, if the file is still the file that `check` names.
pub fn read_range(path: &Path, bytes: Range<u64>, check: &Check) -> Result<Vec<u8>, Failure> {
    let length = bytes.end.saturating_sub(bytes.start);
    if bytes.end > check.stamp.len || length > MAX_READ {
        return Err(Failure::Past { end: bytes.end, len: check.stamp.len });
    }
    let mut file = match File::open(path) {
        // A file that is gone is a change: the scan tells it (A6W-24).
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Err(Failure::Changed),
        other => other.map_err(|error| failed(&error))?,
    };
    if !same(&file, path, &check.stamp)? {
        return Err(Failure::Changed);
    }
    file.seek(SeekFrom::Start(bytes.start)).map_err(|error| failed(&error))?;
    let mut text = Vec::with_capacity(usize::try_from(length).unwrap_or(0));
    for block in blocks(&bytes, check.block.max(1)) {
        if super::abort::stopped() {
            return Err(Failure::Failed("the read was cancelled".into()));
        }
        let from = text.len();
        (&mut file).take(block.end - block.start).read_to_end(&mut text).map_err(|error| failed(&error))?;
        if (text.len() - from) as u64 != block.end - block.start || !sum_fits(check, &block, &text[from..]) {
            return Err(Failure::Changed);
        }
    }
    if !same(&file, path, &check.stamp)? {
        return Err(Failure::Changed);
    }
    Ok(text)
}

/// The parts of `bytes` in each block of `block` bytes.
fn blocks(bytes: &Range<u64>, block: u64) -> impl Iterator<Item = Range<u64>> + use<> {
    let (start, end) = (bytes.start, bytes.end);
    (start / block..end.div_ceil(block)).map(move |n| (n * block).max(start)..((n + 1) * block).min(end))
}

/// Whether `text`, the bytes `part` of one block, has the sum of the scan: a part that is not the
/// whole block as the scan summed it is not checked (a block longer than the window).
fn sum_fits(check: &Check, part: &Range<u64>, text: &[u8]) -> bool {
    let n = part.start / check.block.max(1);
    let whole = part.start == n * check.block && part.end == ((n + 1) * check.block).min(check.stamp.len);
    let Some(sum) = n.checked_sub(check.first).and_then(|at| check.sums.get(usize::try_from(at).ok()?)) else { return true };
    !whole || Sum::of(text) == *sum
}

#[cfg(test)]
#[path = "range_read_tests.rs"]
mod tests;
