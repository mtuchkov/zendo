//! The change of a file of the user from its text of now (ADR 0029, WRITE-17): the read, the edit
//! and the write in place are under one lock. A write in place can leave the file half written for
//! a moment, so an edit of a text that was read outside the lock could start from that half, or
//! from a text that a second zendo changes, and write over the change of the second zendo.
use std::io;
use std::path::Path;
#[cfg(any(test, feature = "testing"))]
use std::{cell, thread};

/// Changes the file `path` under its lock in `locks`: `edit` gets the bytes of the file (none when
/// it is not there), read under the lock, and gives the new bytes, or none for no write. The write
/// is in place, with the backup, as `Locked::write` does (WRITE-8). A backup that waits stops the
/// change before the edit (WRITE-26). The outer error is the error of the file; the inner one is
/// the error of `edit`, and then the file does not change.
pub fn update<E>(
    locks: &Path,
    path: &Path,
    edit: impl FnOnce(Option<&[u8]>) -> Result<Option<Vec<u8>>, E>,
) -> io::Result<Result<(), E>> {
    let locked = super::lock(locks, path)?;
    let old = locked.read()?;
    match edit(old.as_deref()) {
        Ok(Some(new)) => locked.write(old.as_deref(), &new).map(Ok),
        Ok(None) => Ok(Ok(())),
        Err(error) => Ok(Err(error)),
    }
}

/// A second zendo that writes `theirs` to `path` while `writer` runs on a thread (A3R-1): it holds
/// the lock of the file, makes its backup, puts `partial` in the file when there is one, and lets
/// `writer` start. It writes `theirs` whole and drops its backup and its lock when `writer` met the
/// lock and waits: the first pause of `writer` between two tries of a lock waits for that, not for
/// a time, so the meeting does not hang on the speed of the machine. A `writer` that ends with no
/// pause lets the write go on too. Returns what `writer` returned.
#[cfg(any(test, feature = "testing"))]
pub fn meet_halfway<T: Send>(
    locks: &Path,
    path: &Path,
    partial: Option<&[u8]>,
    theirs: &[u8],
    writer: impl FnOnce() -> T + Send,
) -> T {
    use super::Step;
    use std::sync::mpsc::channel;
    let (go, started) = channel();
    let (met, meets) = channel::<()>();
    let (free, freed) = channel::<()>();
    thread::scope(|s| {
        let locked = super::lock(locks, path).expect("the lock of the second zendo");
        let old = locked.read().expect("the read of the second zendo");
        let run = s.spawn(move || {
            started.recv().expect("the second zendo is halfway");
            // The first pause of this thread tells that it met the lock, and waits for its end.
            // `met` lives in a thread-local of this thread: a writer that ends with no pause drops
            // it when its thread ends, and that ends the wait of the second zendo.
            super::pause_hooks::on_first_pause(move || {
                let _ = met.send(());
                let _ = freed.recv();
            });
            writer()
        });
        // The closure owns `go`: a write that fails before its put ends the wait of the writer.
        // Only the first put waits for the writer: a put that restores the file after a failed one
        // does not.
        let meets = cell::Cell::new(Some(meets));
        let disk = move |step: Step| match step {
            Step::Put(file, content) => {
                if let Some(part) = partial {
                    super::disk(Step::Put(file, part))?;
                }
                let _ = go.send(());
                if let Some(meets) = meets.take() {
                    let _ = meets.recv();
                }
                super::disk(Step::Put(file, content))
            }
            step => super::disk(step),
        };
        locked
            .write_with(old.as_deref(), theirs, &disk)
            .expect("the write of the second zendo");
        drop(locked);
        drop(free);
        run.join().expect("the writer")
    })
}

#[cfg(test)]
#[path = "update_tests.rs"]
mod tests;
