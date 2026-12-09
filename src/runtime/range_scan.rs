//! The scan of a large document, off the loop (A6b draft): one streaming read of the file gives
//! its line index, the sum of the bytes of each block of the index, and its stamp, before and
//! after the read. A file that only grew since the scan before is read from its old end, once the
//! bytes of its old last block still have their sum: the index and the windows of the old part
//! stay (A6W-20). The scan stops between two chunks when the core cancels it.
use std::fs::File;
use std::io::{Read as _, Seek, SeekFrom};
use std::path::Path;

use sha2::Digest;

use super::range_read::{failed, stamp};
use crate::core::docs::large::{Failure, Scan, Stamp};
use crate::text::windows::LineIndex;

/// The bytes that the scan reads at a time.
pub const CHUNK: usize = 64 << 10;

/// The sum of the bytes of a block: the first eight bytes of their SHA-256, the same for the same
/// bytes in any chunks.
#[derive(Clone, Default)]
pub struct Sum(sha2::Sha256);

impl Sum {
    pub fn of(bytes: &[u8]) -> u64 {
        let mut sum = Sum::default();
        sum.0.update(bytes);
        sum.end()
    }

    fn end(self) -> u64 {
        let digest = self.0.finalize();
        u64::from_le_bytes(digest[..8].try_into().unwrap_or_default())
    }
}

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
            self.sum.0.update(part);
            if self.index.bytes().is_multiple_of(block) {
                self.sums.push(std::mem::take(&mut self.sum).end());
            }
            chunk = rest;
        }
    }

    fn end(mut self, stamp: Stamp) -> Scan {
        if !self.index.bytes().is_multiple_of(self.index.block()) {
            self.sums.push(self.sum.end());
        }
        self.index.shrink_to_fit();
        Scan { index: self.index, sums: self.sums, stamp }
    }
}

/// The scan of the file at `path`, and whether it extends `known`; `Changed` when the file
/// changed while the scan read it.
pub fn scan(path: &Path, known: Option<Scan>) -> Result<(Scan, bool), Failure> {
    let mut file = File::open(path).map_err(|error| failed(&error))?;
    let before = stamp(&file.metadata().map_err(|error| failed(&error))?);
    let resumed = known.and_then(|known| resume(&mut file, known, &before));
    let grown = resumed.is_some();
    let mut going = resumed.unwrap_or_else(|| Going { index: LineIndex::default(), sums: Vec::new(), sum: Sum::default() });
    file.seek(SeekFrom::Start(going.index.bytes())).map_err(|error| failed(&error))?;
    let mut buffer = vec![0u8; CHUNK];
    loop {
        if super::abort::stopped() {
            return Err(Failure::Failed("the scan was cancelled".into()));
        }
        match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => going.push(&buffer[..read]),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => return Err(failed(&error)),
        }
    }
    let after = stamp(&file.metadata().map_err(|error| failed(&error))?);
    let named = std::fs::metadata(path).map(|metadata| stamp(&metadata)).ok();
    if before != after || named != Some(after) || going.index.bytes() != after.len {
        return Err(Failure::Changed);
    }
    Ok((going.end(after), grown))
}

/// The scan `known` on its way again at its old end, when the file is the same file, grew, and
/// the bytes of its old last block that it summed are the same.
fn resume(file: &mut File, known: Scan, now: &Stamp) -> Option<Going> {
    let old = known.stamp;
    if old.file.is_none() || old.file != now.file || now.len <= old.len || known.index.bytes() != old.len {
        return None;
    }
    let block = known.index.block();
    let start = old.len / block * block;
    let mut going = Going { index: known.index, sums: known.sums, sum: Sum::default() };
    if start < old.len {
        let mut last = Vec::new();
        file.seek(SeekFrom::Start(start)).ok()?;
        (&mut *file).take(old.len - start).read_to_end(&mut last).ok()?;
        if going.sums.pop() != Some(Sum::of(&last)) {
            return None;
        }
        going.sum.0.update(&last);
    }
    Some(going)
}

#[cfg(test)]
#[path = "range_scan_tests.rs"]
mod tests;
