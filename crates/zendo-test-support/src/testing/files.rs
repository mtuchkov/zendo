//! The reads of the files of a test of the core, whose clippy file forbids them (ADR 0049): a
//! test that reads the sources of the core reads them only here. Each function is the one of
//! `std::fs` or of `Path` with its name. A test that answers the core as the runtime does makes
//! its files in memory, not on the disk.
use std::fs::{self, ReadDir};
use std::io;
use std::path::Path;

/// `fs::read_to_string`.
pub fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    fs::read_to_string(path)
}

/// `fs::read_dir`.
pub fn read_dir(path: impl AsRef<Path>) -> io::Result<ReadDir> {
    fs::read_dir(path)
}

/// `Path::is_dir`.
pub fn is_dir(path: impl AsRef<Path>) -> bool {
    path.as_ref().is_dir()
}
