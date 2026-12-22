//! The reads of files from disk for the columns of the places of an answer (ADR 0037). A read must
//! not hold the loop of the session, nor fill the threads for blocking work of tokio:
//!
//! - Only a regular file of at most `MAX_TEXT` bytes is read: a FIFO would wait for a writer.
//! - The files of an answer are read one after another on one thread for blocking work, and each
//!   gives its text as it ends; the answer takes the texts that came within `ANSWER_LIMIT`. The
//!   file of a request, which zendo did not give, has the shorter `REQUEST_LIMIT`.
//! - While an earlier read still runs, as on a mount that does not answer, a new read gives
//!   nothing. So a hung mount holds one thread. The places of an answer then keep the columns of
//!   the server, and a request in a file that zendo did not give sends its column in chars, not
//!   in the units of the server: on a line with chars of more than one unit, the position is off.
//!   A file that zendo gave (`Cmd::Open`) always converts with the text of zendo.
//! - The loop of the session waits for a read: on a hung mount it waits once, up to the limit,
//!   before the next reads give nothing. Meanwhile a stop or a cancel waits too, so a restart of
//!   the server (LSP-16) can come that much later.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::{task, time};

/// The largest file whose text zendo reads for the columns of an answer: 4 MB.
pub(super) const MAX_TEXT: u64 = 4 << 20;

/// The longest wait for the files of an answer: only a mount that does not answer takes so long.
const ANSWER_LIMIT: Duration = Duration::from_secs(10);

/// The longest wait for the file of a request, before the request goes out.
const REQUEST_LIMIT: Duration = Duration::from_secs(2);

/// The reader of a file: its text, or none.
type Reader = fn(&Path) -> Option<Arc<str>>;

/// The disk of a connection: its reader, its limits for a request and for an answer, and whether
/// a read runs.
pub(super) struct Disk {
    reader: Reader,
    limits: (Duration, Duration),
    busy: Arc<AtomicBool>,
}

impl Default for Disk {
    fn default() -> Self {
        Disk::with(read_small, (REQUEST_LIMIT, ANSWER_LIMIT))
    }
}

/// Frees the disk at the end of a read, also when the read panics.
struct Free(Arc<AtomicBool>);

impl Drop for Free {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl Disk {
    /// A disk with the reader `reader` and the limits for a request and for an answer.
    pub fn with(reader: Reader, limits: (Duration, Duration)) -> Disk {
        Disk {
            reader,
            limits,
            busy: Arc::new(AtomicBool::new(false)),
        }
    }

    /// The text of the file of a request, within the limit of a request.
    pub async fn request(&self, path: &Path) -> Option<Arc<str>> {
        self.read(vec![path.to_path_buf()], self.limits.0)
            .await
            .pop()
            .map(|(_, text)| text)
    }

    /// The texts of the files of an answer that came within the limit of an answer.
    pub async fn answer(&self, paths: Vec<PathBuf>) -> Vec<(PathBuf, Arc<str>)> {
        self.read(paths, self.limits.1).await
    }

    /// The texts of the files `paths` that came within `limit`; none while an earlier read runs.
    async fn read(&self, paths: Vec<PathBuf>, limit: Duration) -> Vec<(PathBuf, Arc<str>)> {
        if paths.is_empty() || self.busy.swap(true, Ordering::SeqCst) {
            return Vec::new();
        }
        let (tx, mut rx) = mpsc::unbounded_channel();
        let (free, reader) = (Free(self.busy.clone()), self.reader);
        task::spawn_blocking(move || {
            let _free = free;
            for path in paths {
                let text = reader(&path);
                if text.is_some_and(|text| tx.send((path, text)).is_err()) {
                    return;
                }
            }
        });
        let mut out = Vec::new();
        let deadline = time::sleep(limit);
        tokio::pin!(deadline);
        loop {
            tokio::select! {
                got = rx.recv() => match got {
                    Some(text) => out.push(text),
                    None => return out,
                },
                () = &mut deadline => return out,
            }
        }
    }
}

/// The text of a regular file of at most `MAX_TEXT` bytes; none for a FIFO, a folder, a device or
/// a larger file, so that no read waits for a writer or reads without end.
fn read_small(path: &Path) -> Option<Arc<str>> {
    use std::io::Read;
    let meta = fs::metadata(path)
        .ok()
        .filter(|m| m.is_file() && m.len() <= MAX_TEXT)?;
    let mut text = String::with_capacity(meta.len() as usize);
    fs::File::open(path)
        .ok()?
        .take(MAX_TEXT + 1)
        .read_to_string(&mut text)
        .ok()?;
    (text.len() as u64 <= MAX_TEXT).then(|| Arc::from(text))
}

#[cfg(test)]
#[path = "disk_tests.rs"]
mod tests;
