//! The reads of a large document, off the loop (A6b draft): a read reads one byte range of the
//! file and nothing more, a block at a time, and stops between two blocks when the core cancels it
//! (A6W-21). It checks that the file is still the file of the scan: the same stamp before and
//! after the read, also at its path, or the stamp of the same file grown (A6W-31); as many bytes
//! as the range has; and the sum of each whole block that the scan summed (A6W-22). Else it
//! answers `Failure::Changed`, and the core scans the file again. A range past the end of the
//! scan is a defect of the plan: `Failure::Past`, with no IO (A6W-23).
use crate::core::shared::large_read;
use std::fs::{File, Metadata};
use std::io::{ErrorKind, Read as _, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;

use super::range_scan::scan;
use crate::core::app;
use crate::core::shared::large_read::{Check, Failure, News, Stamp};
use crate::runtime::docs::block_sum::Sum;
use crate::runtime::platform::abort;
use std::{fs, io};

/// The most bytes that one read reads: far more than the ring of a document holds.
pub const MAX_READ: u64 = 256 << 20;

/// Does one command of a large document; a save takes the lock of the file in `locks` (DOC-31).
pub fn perform(command: large_read::Cmd, locks: &Path) -> News {
    match command {
        large_read::Cmd::Save {
            doc,
            ticket,
            path,
            draft,
            copy,
        } => News::Saved {
            doc,
            ticket,
            answer: words(super::large_save::save(locks, &path, &draft, copy)),
            path,
        },
        large_read::Cmd::Keep {
            doc,
            ticket,
            path,
            base,
            key,
        } => News::Kept {
            doc,
            ticket,
            key,
            answer: words(super::large_base::keep(locks, &path, &base, key)),
        },
        large_read::Cmd::Forget { doc, key } => {
            // A copy that stays goes at the next start (DOC-41).
            drop(super::large_base::forget(locks, key));
            News::Forgot { doc }
        }
        large_read::Cmd::Index {
            doc,
            ticket,
            path,
            known,
            held,
        } => {
            let (answer, grown, more) = match scan(&path, known.map(|known| *known), &held) {
                Ok(found) => (Ok(Box::new(found.scan)), found.grown, found.more),
                Err(failure) => (Err(failure), false, false),
            };
            News::Indexed {
                doc,
                ticket,
                answer,
                grown,
                more,
            }
        }
        large_read::Cmd::Read {
            doc,
            part,
            ticket,
            path,
            read,
            check,
        } => {
            let (answer, grown) = match read_range(&path, read.bytes.clone(), &check) {
                Ok((text, grown)) => (Ok(text), grown),
                Err(failure) => (Err(failure), false),
            };
            News::Read {
                doc,
                part,
                ticket,
                read,
                answer,
                grown,
            }
        }
    }
}

/// The answer `result` with the words of its error.
fn words<T>(result: io::Result<T>) -> Result<T, String> {
    result.map_err(|error| error.to_string())
}

/// The message of the root that gives `news` to the large documents, through the docs group
/// (COMP-6): `perform` wraps the answer itself.
pub fn told(news: News) -> app::Msg {
    app::Msg::docs(news)
}

/// The stamp of a file: its size, its times and its device and inode (A6W-2, A6W-22).
pub fn stamp(metadata: &Metadata) -> Stamp {
    #[cfg(unix)]
    let (changed, file) = {
        use std::os::unix::fs::MetadataExt;
        (
            Some((metadata.ctime(), metadata.ctime_nsec())),
            Some((metadata.dev(), metadata.ino())),
        )
    };
    #[cfg(not(unix))]
    let (changed, file) = (None, None);
    Stamp {
        len: metadata.len(),
        modified: metadata.modified().ok(),
        changed,
        file,
    }
}

pub(in crate::runtime) fn failed(error: &io::Error) -> Failure {
    Failure::Failed(error.to_string())
}

/// Whether `now` is the stamp of the file of `old`, longer: the same device and inode (A6W-31).
pub fn grew(old: &Stamp, now: &Stamp) -> bool {
    old.file.is_some() && old.file == now.file && now.len > old.len
}

/// Whether the open file `file` and the file at `path` are the file of `stamp`, and whether one
/// of them grew.
fn same(file: &File, path: &Path, stamp: &Stamp) -> Result<Option<bool>, Failure> {
    let open = self::stamp(&file.metadata().map_err(|error| failed(&error))?);
    let named = fs::metadata(path).map(|named| self::stamp(&named)).ok();
    let fits = |now: &Stamp| *now == *stamp || grew(stamp, now);
    Ok((fits(&open) && named.as_ref().is_some_and(fits))
        .then(|| open != *stamp || named != Some(*stamp)))
}

/// The bytes `bytes` of the file at `path`, if the file is still the file that `check` names, and
/// whether the file grew since the scan.
pub fn read_range(
    path: &Path,
    bytes: Range<u64>,
    check: &Check,
) -> Result<(Vec<u8>, bool), Failure> {
    let length = bytes.end.saturating_sub(bytes.start);
    if bytes.end > check.stamp.len || length > MAX_READ {
        return Err(Failure::Past {
            end: bytes.end,
            len: check.stamp.len,
        });
    }
    let mut file = match File::open(path) {
        // A file that is gone is a change: the scan tells it (A6W-24).
        Err(error) if error.kind() == ErrorKind::NotFound => return Err(Failure::Changed),
        other => other.map_err(|error| failed(&error))?,
    };
    if same(&file, path, &check.stamp)?.is_none() {
        return Err(Failure::Changed);
    }
    file.seek(SeekFrom::Start(bytes.start))
        .map_err(|error| failed(&error))?;
    let mut text = Vec::with_capacity(usize::try_from(length).unwrap_or(0));
    for block in blocks(&bytes, check.block.max(1)) {
        if abort::stopped() {
            return Err(Failure::Failed("the read was cancelled".into()));
        }
        let from = text.len();
        (&mut file)
            .take(block.end - block.start)
            .read_to_end(&mut text)
            .map_err(|error| failed(&error))?;
        if (text.len() - from) as u64 != block.end - block.start
            || !sum_fits(check, &block, &text[from..])
        {
            return Err(Failure::Changed);
        }
    }
    let grown = same(&file, path, &check.stamp)?.ok_or(Failure::Changed)?;
    Ok((text, grown))
}

/// The parts of `bytes` in each block of `block` bytes.
fn blocks(bytes: &Range<u64>, block: u64) -> impl Iterator<Item = Range<u64>> + use<> {
    let (start, end) = (bytes.start, bytes.end);
    (start / block..end.div_ceil(block))
        .map(move |n| (n * block).max(start)..((n + 1) * block).min(end))
}

/// Whether `text`, the bytes `part` of one block, has the sum of the scan: a part that is not the
/// whole block as the scan summed it is not checked (a block longer than the window).
fn sum_fits(check: &Check, part: &Range<u64>, text: &[u8]) -> bool {
    let n = part.start / check.block.max(1);
    let whole =
        part.start == n * check.block && part.end == ((n + 1) * check.block).min(check.stamp.len);
    let Some(sum) = n
        .checked_sub(check.first)
        .and_then(|at| check.sums.get(usize::try_from(at).ok()?))
    else {
        return true;
    };
    !whole || Sum::of(text) == *sum
}

#[cfg(test)]
#[path = "range_read_tests.rs"]
mod tests;
