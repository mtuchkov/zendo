//! The scan and the reads of a large document, off the loop (A6b draft): the scan reads the file
//! once as a stream for its line index (`line_scan`), and a read reads one byte range of it and
//! nothing more. Each read checks that the file is still the file of the scan: the same size and
//! time of change before and after the read, and as many bytes as the range has; else it answers
//! `Failure::Changed`, and the core scans the file again.
use std::fs::{File, Metadata};
use std::io::{Read as _, Seek, SeekFrom};
use std::ops::Range;
use std::path::Path;

use crate::core::docs::large::{Failure, LargeCmd, LargeMsg, Stamp};
use crate::text::windows::LineIndex;

/// Does one command of a large document.
pub fn perform(command: LargeCmd) -> LargeMsg {
    match command {
        LargeCmd::Index { doc, ticket, path } => LargeMsg::Indexed { doc, ticket, answer: scan(&path) },
        LargeCmd::Read { doc, ticket, path, read, stamp } => {
            let answer = read_range(&path, read.bytes.clone(), stamp);
            LargeMsg::Read { doc, ticket, read, answer }
        }
    }
}

/// The stamp of a file: its size, the time of its last change and its inode (A6W-2).
pub fn stamp(metadata: &Metadata) -> Stamp {
    #[cfg(unix)]
    let inode = Some(std::os::unix::fs::MetadataExt::ino(metadata));
    #[cfg(not(unix))]
    let inode = None;
    Stamp { len: metadata.len(), modified: metadata.modified().ok(), inode }
}

fn failed(error: &std::io::Error) -> Failure {
    Failure::Failed(error.to_string())
}

/// The line index of the file at `path` and its stamp; `Changed` when the file changed while the
/// scan read it.
pub fn scan(path: &Path) -> Result<(LineIndex, Stamp), Failure> {
    let before = std::fs::metadata(path).map_err(|error| failed(&error))?;
    let index = super::line_scan::index_file(path).map_err(|error| failed(&error))?;
    let after = std::fs::metadata(path).map_err(|error| failed(&error))?;
    let stamp = self::stamp(&after);
    if self::stamp(&before) != stamp || index.bytes() != stamp.len {
        return Err(Failure::Changed);
    }
    Ok((index, stamp))
}

/// The bytes `bytes` of the file at `path`, if the file still has `stamp`.
pub fn read_range(path: &Path, bytes: Range<u64>, stamp: Stamp) -> Result<Vec<u8>, Failure> {
    let mut file = File::open(path).map_err(|error| failed(&error))?;
    let same = |file: &File| file.metadata().map(|metadata| self::stamp(&metadata) == stamp).map_err(|error| failed(&error));
    if !same(&file)? {
        return Err(Failure::Changed);
    }
    let length = bytes.end.saturating_sub(bytes.start);
    file.seek(SeekFrom::Start(bytes.start)).map_err(|error| failed(&error))?;
    let mut text = Vec::with_capacity(usize::try_from(length).unwrap_or(0));
    (&mut file).take(length).read_to_end(&mut text).map_err(|error| failed(&error))?;
    if text.len() as u64 != length || !same(&file)? {
        return Err(Failure::Changed);
    }
    Ok(text)
}

#[cfg(test)]
#[path = "range_read_tests.rs"]
mod tests;
