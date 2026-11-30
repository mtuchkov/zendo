//! The disk: the service that reads and writes one file of the user for the executor (chapter 14
//! of the zendo book). `SafeFile` is the real one; tests give a slow one.

use std::io;

use crate::tea_demo::core::file::{FileText, Hash, Stored};

/// What the executor asks of the file.
pub trait Disk: Send + Sync {
    fn read(&self) -> io::Result<Stored>;
    fn write(&self, text: &str, base: Option<Hash>) -> io::Result<Written>;
    /// Writes the version of the app over the version from outside, and drops the backup that
    /// holds it. A file that changed again is a new conflict.
    fn keep(&self, text: &str, base: Option<Hash>) -> io::Result<Written>;
    /// Keeps the file with the hash `base`, drops the backup that holds `mine`, and gives the
    /// file that stays. A file that changed again is a new conflict, and nothing is dropped.
    fn take_disk(&self, mine: &str, base: Option<Hash>) -> io::Result<Taken>;
}

#[derive(Debug, PartialEq, Eq)]
pub enum Taken {
    Done(FileText),
    /// The file is not the version that the user saw (WRITE-19).
    Changed(FileText),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Written {
    Done(Hash),
    /// The file is not the base: it holds the version from outside, and the backup holds the
    /// text of the app (WRITE-10, WRITE-19).
    Conflict(FileText),
}
