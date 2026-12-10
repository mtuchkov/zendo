//! The line index of a document by one streaming scan of its file (A6b, draft): a buffer of a
//! fixed size, never the whole file in memory.
use std::io::Read;
use std::path::Path;

use crate::text::windows::LineIndex;

/// The bytes that the scan reads at a time.
pub const SCAN_BUFFER: usize = 64 << 10;

/// The line index of the file at `path`, read from start to end once.
pub fn index_file(path: &Path) -> std::io::Result<LineIndex> {
    let mut file = std::fs::File::open(path)?;
    let mut buffer = vec![0u8; SCAN_BUFFER];
    let mut index = LineIndex::default();
    loop {
        match file.read(&mut buffer) {
            Ok(0) => {
                index.shrink_to_fit();
                return Ok(index);
            }
            Ok(read) => index.push(&buffer[..read]),
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}

#[cfg(test)]
#[path = "line_scan_tests.rs"]
mod tests;
