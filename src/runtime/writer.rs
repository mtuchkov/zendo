//! The writer of the runtime (chapter 14 of the zendo book): one queue for each path. One write
//! of a path runs at one time (WRITE-1); of the requests that wait for it, only the last one stays
//! (WRITE-2). The writes of two paths do not wait for each other.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Instant;

use tokio::sync::mpsc::UnboundedSender;

use crate::core::app::{Cmd, Msg};

/// Does one write and gives its answers.
pub(super) type Does = Arc<dyn Fn(Cmd) -> Vec<Msg> + Send + Sync>;

/// The paths whose write runs, each with the request that waits for it.
type Paths = HashMap<PathBuf, Option<Cmd>>;

struct Shared {
    paths: Mutex<Paths>,
    /// A path has no write any more.
    ended: Condvar,
    does: Does,
    results: UnboundedSender<Msg>,
}

#[derive(Clone)]
pub(super) struct Writer {
    shared: Arc<Shared>,
}

impl Writer {
    pub fn start(does: Does, results: UnboundedSender<Msg>) -> Self {
        Self { shared: Arc::new(Shared { paths: Mutex::default(), ended: Condvar::new(), does, results }) }
    }

    /// A write of a document; returns at once. While a write of its path runs, it waits, in the
    /// place of the request that waited.
    pub fn push(&self, command: Cmd) {
        let Cmd::WriteNote { path, .. } = &command else { return self.shared.answer((self.shared.does)(command)) };
        let mut paths = self.shared.lock();
        if let Some(waiting) = paths.get_mut(path) {
            *waiting = Some(match waiting.take() {
                Some(old) => replace(old, command),
                None => command,
            });
            return;
        }
        paths.insert(path.clone(), None);
        drop(paths);
        // Without a thread of its own, the caller does the write: it is late, not lost.
        let job = Arc::new(Mutex::new(Some(command)));
        let (theirs, shared) = (Arc::clone(&job), Arc::clone(&self.shared));
        let take = |job: &Mutex<Option<Cmd>>| job.lock().unwrap_or_else(|e| e.into_inner()).take();
        let thread = std::thread::Builder::new().name("zendo-write".into());
        if thread.spawn(move || take(&theirs).into_iter().for_each(|command| shared.run(command))).is_err() {
            take(&job).into_iter().for_each(|command| self.shared.run(command));
        }
    }

    /// Waits until no write runs or waits, until `until`; true when none does.
    pub fn settle(&self, until: Option<Instant>) -> bool {
        let mut paths = self.shared.lock();
        while !paths.is_empty() {
            paths = match until {
                None => self.shared.ended.wait(paths).unwrap_or_else(|e| e.into_inner()),
                Some(end) if Instant::now() < end => self.shared.ended.wait_timeout(paths, end - Instant::now()).unwrap_or_else(|e| e.into_inner()).0,
                Some(_) => return false,
            };
        }
        true
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Paths> {
        self.paths.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn answer(&self, messages: Vec<Msg>) {
        messages.into_iter().for_each(|msg| drop(self.results.send(msg)));
    }

    /// The writes of one path, one after the other, until none waits. The answers of a write go
    /// before the queue ends, so that a caller of `settle` finds them.
    fn run(&self, first: Cmd) {
        let Cmd::WriteNote { path, .. } = &first else { return };
        let path = path.clone();
        let mut next = Some(first);
        while let Some(command) = next {
            self.answer((self.does)(command));
            next = self.next(&path);
        }
    }

    /// The request that waits for `path`, or the end of its queue.
    fn next(&self, path: &PathBuf) -> Option<Cmd> {
        let mut paths = self.lock();
        let next = paths.get_mut(path).and_then(Option::take);
        if next.is_none() {
            paths.remove(path);
            self.ended.notify_all();
        }
        next
    }
}

/// The request `new` takes the place of `old`, which never runs (WRITE-2). When the core built
/// `new` on the body of `old` (`queued`), the file holds the base of `old` when `new` runs, so
/// `new` takes that base, and what `old` was built on. Else the core built `new` on the file that
/// an answer told, a change from outside with `old` merged in, and its own base names that file
/// (WRITE-10). The core says which, as no hash can tell it (S71-13).
fn replace(old: Cmd, new: Cmd) -> Cmd {
    let (Cmd::WriteNote { base: under, queued: was_queued, new: fresh, .. }, Cmd::WriteNote { path, body, base, queued, new }) = (old, new) else {
        unreachable!("the queue of a path holds writes of documents")
    };
    match queued {
        true => Cmd::WriteNote { path, body, base: under, queued: was_queued, new: fresh || new },
        false => Cmd::WriteNote { path, body, base, queued, new },
    }
}

#[cfg(test)]
#[path = "writer_tests.rs"]
mod tests;
