//! The writer of the runtime (chapter 14 of the zendo book): one queue for each path. One write
//! of a path runs at one time (WRITE-1); of the requests that wait for it, only the last one stays
//! (WRITE-2). A command of a backup that waits (WRITE-23) has its place in the queue of its path,
//! and no request takes it. The writes of two paths do not wait for each other. Each request of a path has a
//! number, so that a question can wait for the last write of the notes that it reads (COMMAND-7).
use std::collections::{HashMap, VecDeque};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Instant;

use tokio::sync::mpsc::UnboundedSender;

use super::sink::Sink;
use crate::core::app::{Cmd, Msg};
use crate::core::{docs, writes};
use std::thread::Builder;

/// Does one write and gives its answers.
pub(super) type Does = Arc<dyn Fn(Cmd) -> Vec<Msg> + Send + Sync>;

/// The queue of one path.
#[derive(Default)]
struct Queue {
    /// A write of the path runs.
    busy: bool,
    /// The commands that wait, in their order, and the number of requests that each stands for:
    /// of the writes after the last command of a backup, only the last one waits (WRITE-2).
    waiting: VecDeque<(Cmd, u64)>,
    /// The requests of the path that ended, counted from the first one.
    done: u64,
    /// The numbers of the last requests that failed, with the failure.
    failed: Vec<(RangeInclusive<u64>, String)>,
}

/// The failed requests that a path remembers: a question waits for the write of its own step.
const FAILURES: usize = 16;

type Paths = HashMap<PathBuf, Queue>;

struct Shared {
    paths: Mutex<Paths>,
    /// A write ended.
    ended: Condvar,
    /// The number of the last request of each path that `expect` gave.
    asked: Mutex<HashMap<PathBuf, u64>>,
    does: Does,
    /// The answers of `does`: the messages of the root that the dispatch of `perform` wrapped,
    /// or the failure of the guard (COMMAND-10).
    results: UnboundedSender<Msg>,
    /// The news of the writes that the writer tells itself: the end of the requests of a path
    /// (ADR 0043).
    told: Sink<writes::News>,
}

#[derive(Clone)]
pub(super) struct Writer {
    shared: Arc<Shared>,
}

impl Writer {
    /// The writer whose requests `does` does; their answers and the end of the requests of a
    /// path go into the one queue of `told`, in this order (WRITE-2).
    pub fn start(does: Does, told: Sink<writes::News>) -> Self {
        Self {
            shared: Arc::new(Shared {
                paths: Mutex::default(),
                ended: Condvar::new(),
                asked: Mutex::default(),
                does,
                results: told.queue().clone(),
                told,
            }),
        }
    }

    /// The number of the next request of `path`, which the caller pushes after each request that
    /// it numbered before: the requests of a path come in the order of their numbers.
    pub fn expect(&self, path: &Path) -> u64 {
        let mut asked = self.shared.asked.lock().unwrap_or_else(|e| e.into_inner());
        let n = asked.entry(path.to_path_buf()).or_default();
        *n += 1;
        *n
    }

    /// The number of the last request of `path`, while it has not ended.
    pub fn pending(&self, path: &Path) -> Option<u64> {
        let last = *self
            .shared
            .asked
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(path)?;
        let done = self.shared.lock().get(path).map_or(0, |q| q.done);
        (done < last).then_some(last)
    }

    /// Waits until the request `number` of `path` ended, or a request that took its place: the
    /// failure, when it did not write the file.
    pub fn wait_for(&self, path: &Path, number: u64) -> Result<(), String> {
        let paths = self.shared.lock();
        let paths = self
            .shared
            .ended
            .wait_while(paths, |paths| {
                paths.get(path).is_none_or(|q| q.done < number)
            })
            .unwrap_or_else(|e| e.into_inner());
        paths[path]
            .failed
            .iter()
            .find(|(r, _)| r.contains(&number))
            .map_or(Ok(()), |(_, why)| Err(why.clone()))
    }

    /// A write of a document; returns at once. While a write of its path runs, it waits, in the
    /// place of the request that waited.
    pub fn push(&self, command: Cmd) {
        let Some(path) = path_of(&command) else {
            return self.shared.answer((self.shared.does)(command));
        };
        let mut paths = self.shared.lock();
        let queue = paths.entry(path.clone()).or_default();
        if queue.busy {
            let stands = u64::from(write_path(&command).is_some());
            match queue.waiting.pop_back() {
                Some((old, before)) if stands == 1 && write_path(&old).is_some() => {
                    queue.waiting.push_back((replace(old, command), before + 1))
                }
                last => queue
                    .waiting
                    .extend(last.into_iter().chain([(command, stands)])),
            }
            return;
        }
        queue.busy = true;
        drop(paths);
        // Without a thread of its own, the caller does the write: it is late, not lost.
        let job = Arc::new(Mutex::new(Some(command)));
        let (theirs, shared) = (Arc::clone(&job), Arc::clone(&self.shared));
        let take = |job: &Mutex<Option<Cmd>>| job.lock().unwrap_or_else(|e| e.into_inner()).take();
        let thread = Builder::new().name("zendo-write".into());
        if thread
            .spawn(move || {
                take(&theirs)
                    .into_iter()
                    .for_each(|command| shared.run(command))
            })
            .is_err()
        {
            take(&job)
                .into_iter()
                .for_each(|command| self.shared.run(command));
        }
    }

    /// No write runs or waits.
    #[cfg(test)]
    pub(super) fn idle(&self) -> bool {
        !self.shared.lock().values().any(|q| q.busy)
    }

    /// The commands that wait in the queue of `path`.
    #[cfg(test)]
    pub(super) fn waiting(&self, path: &Path) -> usize {
        self.shared.lock().get(path).map_or(0, |q| q.waiting.len())
    }

    /// Waits until no write runs or waits, until `until`; true when none does.
    pub fn settle(&self, until: Option<Instant>) -> bool {
        let mut paths = self.shared.lock();
        while paths.values().any(|q| q.busy) {
            paths = match until {
                None => self
                    .shared
                    .ended
                    .wait(paths)
                    .unwrap_or_else(|e| e.into_inner()),
                Some(end) if Instant::now() < end => {
                    self.shared
                        .ended
                        .wait_timeout(paths, end - Instant::now())
                        .unwrap_or_else(|e| e.into_inner())
                        .0
                }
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
        messages
            .into_iter()
            .for_each(|msg| drop(self.results.send(msg)));
    }

    /// The writes of one path, one after the other, until none waits. The answers of a write go
    /// before the write counts as ended, so that a caller of `settle` or `wait_for` finds them.
    fn run(&self, first: Cmd) {
        let Some(path) = path_of(&first).cloned() else {
            return;
        };
        let stands = u64::from(write_path(&first).is_some());
        let mut next = Some((first, stands));
        while let Some((command, stands)) = next {
            let write = write_path(&command).is_some();
            let answers = (self.does)(command);
            let failed = failure(&path, &answers).filter(|_| write);
            self.answer(answers);
            next = self.next(&path, (stands, write), failed);
        }
    }

    /// A command of `path` that stood for `stands` requests ended (`write`: a write of a
    /// document); the request that waits, or the end of the queue.
    fn next(
        &self,
        path: &Path,
        (stands, write): (u64, bool),
        failed: Option<String>,
    ) -> Option<(Cmd, u64)> {
        let mut paths = self.lock();
        let queue = paths.entry(path.to_path_buf()).or_default();
        queue.done += stands;
        if let Some(why) = failed {
            queue
                .failed
                .push((queue.done + 1 - stands..=queue.done, why));
            let old = queue.failed.len().saturating_sub(FAILURES);
            queue.failed.drain(..old);
        }
        // The core counts the requests that the runtime ended, also the ones that a later request
        // took the place of (WRITE-2, S76-21); before a wait for the writes ends.
        if write {
            self.told.send(writes::News::Ended {
                path: path.to_path_buf(),
                done: queue.done,
            });
        }
        let next = queue.waiting.pop_front();
        queue.busy = next.is_some();
        self.ended.notify_all();
        next
    }
}

/// The path of a command that goes into the queue of a path: a write of a document, or a command
/// of its backup.
fn path_of(command: &Cmd) -> Option<&PathBuf> {
    match command {
        Cmd::Docs(docs::Cmd::Conflicts(r)) => r.path(),
        command => write_path(command),
    }
}

/// The path of the write of a document that `command` is; none for any other command.
pub(super) fn write_path(command: &Cmd) -> Option<&PathBuf> {
    match command {
        Cmd::Docs(docs::Cmd::Writes(writes::Cmd::Write { path, .. })) => Some(path),
        _ => None,
    }
}

/// Why the write of `path` with the answers `answers` did not write the file; none when it did.
fn failure(path: &Path, answers: &[Msg]) -> Option<String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    match answers.iter().find_map(|msg| {
        if let Msg::Docs(docs::News::Writes(writes::News::Written { result, .. })) = msg {
            Some(result)
        } else {
            None
        }
    }) {
        Some(Ok(_)) => None,
        Some(Err(why)) => Some(why.clone()),
        None if answers.iter().any(|msg| {
            matches!(
                msg,
                Msg::Docs(docs::News::Writes(writes::News::Waits { .. }))
            )
        }) =>
        {
            Some(format!("{name}: {name}~~ waits for a choice"))
        }
        None => Some(format!("{name}: the file changed outside zendo")),
    }
}

/// The request `new` takes the place of `old`, which never runs (WRITE-2). When the core built
/// `new` on the body of `old` (`queued`), the file holds the base of `old` when `new` runs, so
/// `new` takes that base, and what `old` was built on. Else the core built `new` on the file that
/// an answer told, a change from outside with `old` merged in, and its own base names that file
/// (WRITE-10). The core says which, as no hash can tell it (S71-13).
fn replace(old: Cmd, new: Cmd) -> Cmd {
    use crate::core::writes::Cmd::Write;
    let (
        Cmd::Docs(docs::Cmd::Writes(Write {
            base: under,
            queued: was_queued,
            new: fresh,
            ..
        })),
        Cmd::Docs(docs::Cmd::Writes(Write {
            path,
            body,
            base,
            queued,
            new,
        })),
    ) = (old, new)
    else {
        unreachable!("the queue of a path holds writes of documents")
    };
    let write = match queued {
        true => Write {
            path,
            body,
            base: under,
            queued: was_queued,
            new: fresh || new,
        },
        false => Write {
            path,
            body,
            base,
            queued,
            new,
        },
    };
    Cmd::docs(write)
}

#[cfg(test)]
#[path = "writer_tests.rs"]
mod tests;
