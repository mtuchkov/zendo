//! The scan of a large document, off the loop (A6b draft): one streaming read of the file gives
//! its line index, the sum of the bytes of each block of the index, and its stamp. The scan reads
//! the bytes that the file has at its start: a file that grows meanwhile is news, told with
//! `more`, not a change (A6W-31). A file that only grew since the scan before is read from its old
//! end, once the blocks of the bytes that the owner names (its windows, the read that saw the last
//! change, a spot that goes round the file), the last whole block and the last part still have
//! their sums: the index and the windows of the old part stay (A6W-20, A6W-30, A6W-40, A6W-41). The scan stops
//! between two chunks when the core cancels it.
use std::fs::File;
use std::io::{ErrorKind, Read as _, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;

use super::range_read::{failed, grew, stamp};
use crate::core::shared::large_read::{Failure, Scan, Stamp};
use crate::runtime::platform::abort;
use crate::runtime::platform::block_sum::Sum;
use crate::text::windows::LineIndex;
use std::collections::BTreeSet;
use std::{fs, mem};

/// The bytes that the scan reads at a time.
pub const CHUNK: usize = 64 << 10;

/// A scan on its way: the index, the sums of the whole blocks, and the sum of the block that the
/// scan is in.
struct Going {
    index: LineIndex,
    sums: Vec<u64>,
    sum: Sum,
}

impl Going {
    fn push(&mut self, mut chunk: &[u8]) {
        let block = self.index.block();
        while !chunk.is_empty() {
            let room = usize::try_from(block - self.index.bytes() % block).unwrap_or(usize::MAX);
            let (part, rest) = chunk.split_at(room.min(chunk.len()));
            self.index.push(part);
            self.sum.update(part);
            if self.index.bytes().is_multiple_of(block) {
                self.sums.push(mem::take(&mut self.sum).end());
            }
            chunk = rest;
        }
    }

    fn end(mut self, stamp: Stamp) -> Scan {
        if !self.index.bytes().is_multiple_of(self.index.block()) {
            self.sums.push(self.sum.end());
        }
        self.index.shrink_to_fit();
        Scan {
            index: self.index,
            sums: self.sums,
            stamp,
        }
    }
}

/// What a scan found: the scan, whether it extends the scan before, and whether the file grew
/// while it ran.
pub struct Found {
    pub scan: Scan,
    pub grown: bool,
    pub more: bool,
}

/// The scan of the file at `path`, which extends `known` when the file only grew and the bytes
/// `held` of its windows did not change; `Changed` when the file changed while the scan read it,
/// other than by an append.
pub fn scan(path: &Path, known: Option<Scan>, held: &[Range<u64>]) -> Result<Found, Failure> {
    let file = File::open(path).map_err(|error| failed(&error))?;
    let before = stamp(&file.metadata().map_err(|error| failed(&error))?);
    scan_open(file, path, before, (known, held))
}

/// The scan of `file`, open at `path`, whose stamp was `before` at the start of the scan.
fn scan_open(
    mut file: File,
    path: &Path,
    before: Stamp,
    (known, held): (Option<Scan>, &[Range<u64>]),
) -> Result<Found, Failure> {
    let resumed = known.and_then(|known| resume(&mut file, known, held, &before));
    let grown = resumed.is_some();
    let mut going = resumed.unwrap_or_else(|| Going {
        index: LineIndex::default(),
        sums: Vec::new(),
        sum: Sum::default(),
    });
    file.seek(SeekFrom::Start(going.index.bytes()))
        .map_err(|error| failed(&error))?;
    let mut buffer = vec![0u8; CHUNK];
    while going.index.bytes() < before.len {
        if abort::stopped() {
            return Err(Failure::Failed("the scan was cancelled".into()));
        }
        let want = usize::try_from(before.len - going.index.bytes())
            .unwrap_or(CHUNK)
            .min(CHUNK);
        match file.read(&mut buffer[..want]) {
            Ok(0) => return Err(Failure::Changed),
            Ok(read) => going.push(&buffer[..read]),
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(failed(&error)),
        }
    }
    let after = stamp(&file.metadata().map_err(|error| failed(&error))?);
    let named = fs::metadata(path).map(|metadata| stamp(&metadata)).ok();
    let fits = |now: &Stamp| *now == before || grew(&before, now);
    if !fits(&after) || !named.as_ref().is_some_and(fits) {
        return Err(Failure::Changed);
    }
    Ok(Found {
        scan: going.end(before),
        grown,
        more: after != before || named != Some(before),
    })
}

/// The scan `known` on its way again at its old end, when the file is the same file, grew, and
/// the blocks of `held`, the last whole block and the last part still have their sums.
fn resume(file: &mut File, known: Scan, held: &[Range<u64>], now: &Stamp) -> Option<Going> {
    let old = known.stamp;
    if !grew(&old, now) || known.index.bytes() != old.len {
        return None;
    }
    let block = known.index.block();
    let whole = old.len / block;
    let mut checked: BTreeSet<u64> = held
        .iter()
        .flat_map(|bytes| bytes.start / block..bytes.end.div_ceil(block))
        .filter(|n| *n < whole)
        .collect();
    checked.extend(whole.checked_sub(1));
    let start = whole * block;
    for n in checked {
        let sum = Sum::of(&read_at(file, n * block..(n + 1) * block)?);
        if known.sums.get(usize::try_from(n).ok()?) != Some(&sum) {
            return None;
        }
    }
    let mut going = Going {
        index: known.index,
        sums: known.sums,
        sum: Sum::default(),
    };
    if start < old.len {
        let last = read_at(file, start..old.len)?;
        if going.sums.pop() != Some(Sum::of(&last)) {
            return None;
        }
        going.sum.update(&last);
    }
    Some(going)
}

/// The bytes `bytes` of `file`, all of them.
fn read_at(file: &mut File, bytes: Range<u64>) -> Option<Vec<u8>> {
    let mut text = Vec::new();
    file.seek(SeekFrom::Start(bytes.start)).ok()?;
    (&mut *file)
        .take(bytes.end - bytes.start)
        .read_to_end(&mut text)
        .ok()?;
    (text.len() as u64 == bytes.end - bytes.start).then_some(text)
}

#[cfg(test)]
#[path = "range_scan_tests.rs"]
mod tests;
