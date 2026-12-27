//! The backup `name~~` that waits for the choice of the user (WRITE-23, WRITE-26): the read of the
//! file and of its backup, the text of zendo kept beside a file in a conflict (WRITE-19), and the
//! two choices (WRITE-29), each under the lock of the file. Until the file has the text of the
//! backup whole, the backup stays: a stop of zendo on the way loses neither version (FAIL-7).
use std::fs;
use std::io;

use super::found;
use super::in_place::{Disk, Locked, Step, disk, no_link_to_no_file, same_access, waits};
use std::path::Path;

/// The bytes of a file and of its backup; none for a file that is not there.
pub type Bytes = (Option<Vec<u8>>, Option<Vec<u8>>);

impl Locked {
    /// The bytes of the file and of its backup (WRITE-23). A backup that names no file, also a
    /// link through a file, is no backup (WRITE-23, WRITE-26).
    pub fn versions(&self) -> io::Result<Bytes> {
        let backup = match fs::read(&self.backup) {
            Err(e) if super::no_file(&e) => None,
            read => Some(read?),
        };
        Ok((found(fs::read(&self.path))?, backup))
    }

    /// Whether the backup of the file is there, a backup that waits for the choice of the user
    /// (WRITE-26): a write waits for it. It reads no byte, and reads the name as `holds_backup`
    /// does: a link that zendo cannot follow counts as a backup that is there, so that no write
    /// goes past a backup that zendo cannot read; no file is no backup, as `versions` reads it. A
    /// look at `name~~` that fails is no backup here; each write still fails with the error of the
    /// system, in `no_backup` or, for `keep_beside`, at its temp file or its link.
    pub fn backup_there(&self) -> bool {
        super::holds_backup(&self.backup)
    }

    /// Keeps `text` in a new backup beside the file, which keeps what it holds (WRITE-19). A
    /// backup that is there stays as it is (WRITE-30). The backup gets the permissions of the
    /// file, where the file is there (WRITE-5), and is on the disk when this returns. It is whole
    /// or not there: the text goes into a hidden new file, which then gets the name of the backup
    /// by a link, which no name that is there takes (S74-8).
    pub fn keep_beside(&self, text: &[u8]) -> io::Result<()> {
        self.keep_beside_with(text, &disk)
    }

    pub(crate) fn keep_beside_with(&self, text: &[u8], disk: Disk) -> io::Result<()> {
        super::stop::alive()?;
        // A `name~~` that is a link to no file is no backup: it goes first (WRITE-40).
        no_link_to_no_file(&self.backup)?;
        let temp = super::temp_beside(&self.backup);
        let named = disk(Step::Backup(&temp, text))
            .and_then(|()| {
                if self.path.exists() {
                    same_access(&self.path, &temp)
                } else {
                    Ok(())
                }
            })
            .and_then(|()| disk(Step::Folder(&temp)))
            .and_then(|()| self.name_backup(&temp, disk));
        drop(fs::remove_file(&temp));
        named.and_then(|()| disk(Step::Folder(&self.backup)))
    }

    /// The whole file `temp` gets the name of the backup, which no name that is there loses
    /// (WRITE-30): a link; where the file system has no links, a rename while no backup is there,
    /// under the lock of zendo.
    fn name_backup(&self, temp: &Path, disk: Disk) -> io::Result<()> {
        let there = || fs::symlink_metadata(&self.backup).is_ok();
        match disk(Step::Link(temp, &self.backup)) {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists || there() => {
                Err(waits(&self.shown(&self.backup)))
            }
            Err(_) => fs::rename(temp, &self.backup),
            linked => linked,
        }
    }

    /// The choice of the backup: its bytes go in place into the file, which keeps its identity
    /// (WRITE-5), and then the backup goes (WRITE-29).
    pub fn choose_backup(&self) -> io::Result<()> {
        self.choose_backup_with(&disk)
    }

    pub(crate) fn choose_backup_with(&self, disk: Disk) -> io::Result<()> {
        super::stop::alive()?;
        let bytes = fs::read(&self.backup)?;
        disk(Step::Put(&self.path, &bytes))?;
        self.choose_file_with(disk)
    }

    /// The choice of the file: the backup goes, and its name goes from the disk (WRITE-29).
    pub fn choose_file(&self) -> io::Result<()> {
        self.choose_file_with(&disk)
    }

    pub(crate) fn choose_file_with(&self, disk: Disk) -> io::Result<()> {
        super::stop::alive()?;
        found(fs::remove_file(&self.backup))?;
        disk(Step::Folder(&self.backup))
    }
}

#[cfg(test)]
#[path = "backup_tests.rs"]
mod tests;
