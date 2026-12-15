//! A file of the user on the disk (chapter 14 of the zendo book). A write goes in place, with a
//! backup `name~` that is on the disk first, under a lock, and only over the version that the
//! core knows. It holds nothing of what the file means: each file of the app behaves the same.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};

use super::disk::{Disk, Taken, Written};
use crate::tea_demo::core::file::{FileText, Hash, Stored};
#[cfg(test)]
use std::cell::RefCell;
#[cfg(test)]
use std::sync::mpsc::{Receiver, Sender};
use std::thread;

const LOCK_TRIES: u32 = 50;
const LOCK_PAUSE: Duration = Duration::from_millis(20);

/// The step that puts bytes on the disk. A test replaces it, to stop a write halfway.
type Put = Box<dyn Fn(&Path, &[u8], Option<u32>) -> io::Result<()> + Send + Sync>;

pub struct SafeFile {
    path: PathBuf,
    put: Put,
}

/// The bytes of the file as they are on the disk. A backup and a restore need them whole, also
/// when they are not text.
struct Bytes(Vec<u8>);

impl Bytes {
    fn hash(&self) -> Hash {
        Hash(Sha256::digest(&self.0).into())
    }

    /// For the core: what is not text shows as a mark, and the hash is of the bytes, so a write
    /// over this file names exactly this file as its base (WRITE-13).
    fn text(&self) -> FileText {
        FileText {
            text: String::from_utf8_lossy(&self.0).into_owned(),
            hash: self.hash(),
        }
    }
}

impl SafeFile {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            put: Box::new(write_synced),
        }
    }

    pub fn backup(&self) -> PathBuf {
        with_suffix(&self.path, "~")
    }

    /// An advisory lock against a second program of ours (WRITE-17). It lives in a file of its
    /// own, because a lock on the file would have to create it. A lock that is held too long
    /// gives an error, not a wait without end.
    fn lock(&self) -> io::Result<File> {
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(with_suffix(&self.path, ".lock"))?;
        for _ in 0..LOCK_TRIES {
            match file.try_lock() {
                Ok(()) => return Ok(file),
                Err(TryLockError::WouldBlock) => pause(),
                Err(TryLockError::Error(error)) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            "a different program holds its lock",
        ))
    }

    fn current(&self) -> io::Result<Option<Bytes>> {
        found(fs::read(&self.path)).map(|bytes| bytes.map(Bytes))
    }

    /// The backup as the core gets it: text, with a mark in place of what is not text. A backup
    /// that cannot be read fails with its own name (FAIL-6).
    fn backup_text(&self) -> io::Result<Option<String>> {
        let backup = self.backup();
        let bytes = found(fs::read(&backup))
            .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", name(&backup))))?;
        Ok(bytes.map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
    }

    /// Truncates and writes the file, so that it keeps its links, owner and permissions
    /// (WRITE-5), and syncs it to the disk.
    fn overwrite(&self, content: &[u8]) -> io::Result<()> {
        (self.put)(&self.path, content, None)
    }

    /// The backup is on the disk before the file changes: a stop at any moment leaves one whole
    /// version (FAIL-2, FAIL-7). It is private from its first byte, and then takes the
    /// permissions of the file, so it shows the content to nobody who cannot read the file
    /// (WRITE-5). A part of a backup is no version: it goes, so that it does not stop the next
    /// write (WRITE-26).
    fn back_up(&self, content: &[u8]) -> io::Result<()> {
        let made =
            (self.put)(&self.backup(), content, Some(0o600)).and_then(|()| {
                match fs::metadata(&self.path) {
                    Ok(file) => fs::set_permissions(self.backup(), file.permissions()),
                    Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
                    Err(e) => Err(e),
                }
            });
        if made.is_err() {
            let _ = fs::remove_file(self.backup());
        }
        made
    }

    /// Only for a backup that this call made, or that holds the version of this demo.
    fn drop_backup(&self) -> io::Result<()> {
        found(fs::remove_file(self.backup())).map(drop)
    }

    /// A backup that is on the disk and is not of this call is a conflict that waits for a
    /// choice, or a write that did not end. Nothing is written over it, and nothing removes it
    /// (WRITE-26). The next start shows its two versions as a conflict (WRITE-23), so the
    /// failure names the backup and that step (FAIL-6).
    fn waits(&self) -> io::Error {
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!(
                "{} waits for a choice; start the demo again",
                name(&self.backup())
            ),
        )
    }

    /// For "keep mine" in a dialog that is old: the backup holds the version of a new conflict
    /// of a second demo. This demo still shows its own version, so the next step is in that
    /// demo, and not a new start, which would lose the version (FAIL-6).
    fn of_another_demo(&self) -> io::Error {
        let other = format!(
            "{} is the conflict of another demo; settle that one first",
            name(&self.backup())
        );
        io::Error::new(io::ErrorKind::AlreadyExists, other)
    }

    /// After a write that failed: the file has the content that it had before (FAIL-2, WRITE-6).
    /// A write that failed before it changed the file left nothing to do. Else the old content
    /// goes back in place, so that the file keeps its identity (WRITE-5), and a file that was
    /// not there goes again.
    fn undo(&self, old: Option<&Bytes>) -> io::Result<()> {
        let old = old.map(|bytes| bytes.0.as_slice());
        if self
            .current()
            .is_ok_and(|now| now.as_ref().map(|bytes| bytes.0.as_slice()) == old)
        {
            return Ok(());
        }
        match old {
            Some(content) => self.overwrite(content),
            None => found(fs::remove_file(&self.path)).map(drop),
        }
    }

    /// Under the lock, so that a read never sees a write halfway.
    fn read_both(&self) -> io::Result<Stored> {
        let _lock = self.lock()?;
        Ok(Stored {
            file: self.current()?.map(|bytes| bytes.text()),
            backup: self.backup_text()?,
        })
    }

    fn write_in_place(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        let _lock = self.lock()?;
        // A backup that cannot be read fails here with its reason: a new start would not show
        // its versions.
        if self.backup_text()?.is_some() {
            return Err(self.waits());
        }
        // WRITE-15: the hash again, directly before the write. A deleted file holds nothing to
        // lose, so it takes the write.
        let current = self.current()?;
        if let Some(outside) = current.as_ref().filter(|bytes| Some(bytes.hash()) != base) {
            self.back_up(text.as_bytes())?;
            return Ok(Written::Conflict(outside.text()));
        }
        // WRITE-8: backup, write in place, then drop the backup.
        if let Some(old) = &current {
            self.back_up(&old.0)?;
        }
        if let Err(error) = self.overwrite(text.as_bytes()) {
            // The backup goes only when the file has its old content again. If the content does
            // not go back, `?` leaves here, and the backup stays for the next start (FAIL-7).
            self.undo(current.as_ref())?;
            self.drop_backup()?;
            return Err(error);
        }
        self.drop_backup()?;
        Ok(Written::Done(hash(text)))
    }

    fn keep_mine(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        let _lock = self.lock()?;
        let current = self.current()?;
        if let Some(outside) = current.as_ref().filter(|bytes| Some(bytes.hash()) != base) {
            return Ok(Written::Conflict(outside.text()));
        }
        // The backup holds this text while the file changes, so a stop at any moment leaves it
        // for the next start (FAIL-7). A second demo can have settled the conflict and dropped
        // the backup: then it is made again. A backup with a different version is a new conflict
        // of that demo, and this write keeps away from its file (WRITE-26).
        match self.backup_text()? {
            Some(held) if held == text => {}
            Some(_) => return Err(self.of_another_demo()),
            None => self.back_up(text.as_bytes())?,
        }
        // If the write fails, the version from outside goes back and the backup stays, so the
        // conflict is as it was and the user chooses again.
        if let Err(error) = self.overwrite(text.as_bytes()) {
            self.undo(current.as_ref())?;
            return Err(error);
        }
        self.drop_backup()?;
        Ok(Written::Done(hash(text)))
    }

    fn take_theirs(&self, mine: &str, base: Option<Hash>) -> io::Result<Taken> {
        let _lock = self.lock()?;
        let file = self
            .current()?
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "it is gone"))?;
        if Some(file.hash()) != base {
            return Ok(Taken::Changed(file.text()));
        }
        // A backup that is gone, or that holds a different version, is of a second demo: it
        // settled the same conflict, or it waits with a new one (WRITE-26).
        if self.backup_text()?.is_some_and(|held| held == mine) {
            self.drop_backup()?;
        }
        Ok(Taken::Done(file.text()))
    }

    /// FAIL-6: the message of a failure names the file.
    fn named<T>(&self, result: io::Result<T>) -> io::Result<T> {
        result
            .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", name(&self.path))))
    }
}

impl Disk for SafeFile {
    fn read(&self) -> io::Result<Stored> {
        self.named(self.read_both())
    }

    fn write(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        self.named(self.write_in_place(text, base))
    }

    fn keep(&self, text: &str, base: Option<Hash>) -> io::Result<Written> {
        self.named(self.keep_mine(text, base))
    }

    fn take_disk(&self, mine: &str, base: Option<Hash>) -> io::Result<Taken> {
        self.named(self.take_theirs(mine, base))
    }
}

pub fn hash(text: &str) -> Hash {
    Hash(Sha256::digest(text.as_bytes()).into())
}

/// A file that is not there is an answer, not a failure.
fn found<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// The pause between two tries of the lock. In a test, the first pause of a thread tells the test
/// that the thread waits for the lock, and waits until the test lets it go on.
fn pause() {
    #[cfg(test)]
    if let Some((tell, gate)) = FIRST_PAUSE.with(RefCell::take) {
        let _ = tell.send(());
        let _ = gate.recv();
    }
    thread::sleep(LOCK_PAUSE);
}

#[cfg(test)]
thread_local! {
    /// What the first pause of this thread tells, and the gate where it waits.
    static FIRST_PAUSE: RefCell<Option<(Sender<()>, Receiver<()>)>> = const { RefCell::new(None) };
}

/// The first pause of this thread between two tries of the lock sends to `tell`, then waits
/// until `gate` gets a message or closes.
#[cfg(test)]
fn on_first_pause(tell: Sender<()>, gate: Receiver<()>) {
    FIRST_PAUSE.with(|first| *first.borrow_mut() = Some((tell, gate)));
}

/// Writes `content` to the disk. `mode` is for a file that the call creates; a file that is
/// there keeps its own permissions.
fn write_synced(path: &Path, content: &[u8], mode: Option<u32>) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.create(true).truncate(true).write(true);
    if let Some(mode) = mode {
        options.mode(mode);
    }
    let mut file = options.open(path)?;
    file.write_all(content)?;
    file.sync_all()
}

/// The name of a file for a message: the user knows the folder.
fn name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

#[cfg(test)]
#[path = "safe_file_tests.rs"]
mod tests;
