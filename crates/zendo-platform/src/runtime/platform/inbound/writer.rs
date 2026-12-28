//! The writer of the runtime (chapter 14 of the zendo book): one queue for each path. One write
//! of a path runs at one time (WRITE-1); of the requests that wait for it, only the last one stays
//! (WRITE-2). A command of a backup that waits (WRITE-23) has its place in the queue of its path,
//! and no request takes it. The writes of two paths do not wait for each other. Each request of a path has a
//! number, so that a question can wait for the last write of the notes that it reads (COMMAND-7).
use crate::core::shared::writes_io;
use std::collections::{HashMap, VecDeque};
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Instant;

use tokio::sync::mpsc::UnboundedSender;

use super::outlet::Outlet;
use super::route::Route;
use std::thread::Builder;

/// Does one write and gives its answers.
pub type Does<R> = Arc<dyn Fn(<R as Route>::Cmd) -> Vec<<R as Route>::Msg> + Send + Sync>;

/// What the router knows of the commands of the writer (WRITE-1, WRITE-2), so that the writer
/// matches no command of a pillar (PILLAR-18).
pub struct Keys<R: Route> {
    /// The command goes to the writer: a write of a document, or a command of its backup.
    pub goes: fn(&R::Cmd) -> bool,
    /// The path of the queue of a command; none: the writer does it at once.
    pub queue: fn(&R::Cmd) -> Option<&PathBuf>,
    /// The path of the write of a document that a command is: a request with a number.
    pub write: fn(&R::Cmd) -> Option<&PathBuf>,
    /// Why a write of the path did not write the file, by its answers; none when it did.
    pub failure: fn(&Path, &[R::Msg]) -> Option<String>,
    /// The request `new` takes the place of the request `old`, which never runs (WRITE-2).
    pub replace: fn(R::Cmd, R::Cmd) -> R::Cmd,
    /// The answer of a write that stood for the requests up to the number given, which tells it.
    pub numbered: fn(R::Msg, u64) -> R::Msg,
}

impl<R: Route> Clone for Keys<R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<R: Route> Copy for Keys<R> {}

/// The outlet of the news of the writes, which carries the queue of the answers of `does` too:
/// one value carries both ways, so they reach the same queue in the order of the sends (ADR 0043,
/// COMP-6, WRITE-2).
pub trait Told<M>: Outlet<writes_io::News> {
    /// The queue under the outlet, for what is wrapped already: the answers of `does`.
    fn queue(&self) -> &UnboundedSender<M>;
}

/// The queue of one path.
struct Queue<C> {
    /// A write of the path runs.
    busy: bool,
    /// The commands that wait, in their order, and the number of requests that each stands for:
    /// of the writes after the last command of a backup, only the last one waits (WRITE-2).
    waiting: VecDeque<(C, u64)>,
    /// The requests of the path that ended, counted from the first one.
    done: u64,
    /// The numbers of the last requests that failed, with the failure.
    failed: Vec<(RangeInclusive<u64>, String)>,
}

impl<C> Default for Queue<C> {
    fn default() -> Self {
        Self {
            busy: false,
            waiting: VecDeque::new(),
            done: 0,
            failed: Vec::new(),
        }
    }
}

/// The failed requests that a path remembers: a question waits for the write of its own step.
const FAILURES: usize = 16;

type Paths<C> = HashMap<PathBuf, Queue<C>>;

struct Shared<R: Route> {
    paths: Mutex<Paths<R::Cmd>>,
    /// A write ended.
    ended: Condvar,
    /// The number of the last request of each path that `expect` gave.
    asked: Mutex<HashMap<PathBuf, u64>>,
    does: Does<R>,
    /// The answers of `does`: the messages of the root that the dispatch of `perform` wrapped.
    results: UnboundedSender<R::Msg>,
    /// The news of the writes that the writer tells itself, into the same queue: the end of the
    /// requests of a path (ADR 0043).
    told: Box<dyn Told<R::Msg>>,
    /// What the router knows of the commands.
    keys: Keys<R>,
}

pub struct Writer<R: Route> {
    shared: Arc<Shared<R>>,
}

impl<R: Route> Clone for Writer<R> {
    fn clone(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
        }
    }
}

impl<R: Route> Writer<R> {
    /// The writer whose requests `does` does; their answers and the end of the requests of a
    /// path go into the one queue of `told`, in this order (WRITE-2). `keys` come from the router.
    pub fn start(does: Does<R>, told: Box<dyn Told<R::Msg>>, keys: Keys<R>) -> Self {
        Self {
            shared: Arc::new(Shared {
                paths: Mutex::default(),
                ended: Condvar::new(),
                asked: Mutex::default(),
                does,
                results: told.queue().clone(),
                told,
                keys,
            }),
        }
    }

    /// The number of the next request of `path`, which the caller pushes after each request that
    /// it numbered before: the requests of a path come in the order of their numbers.
    pub fn expect(&self, path: &Path) -> u64 {
        let mut asked = self.shared.asked.lock().unwrap();
        let n = asked.entry(path.to_path_buf()).or_default();
        *n += 1;
        *n
    }

    /// The number of the last request of `path`, while it has not ended.
    pub fn pending(&self, path: &Path) -> Option<u64> {
        let last = *self.shared.asked.lock().unwrap().get(path)?;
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
            .unwrap();
        paths[path]
            .failed
            .iter()
            .find(|(r, _)| r.contains(&number))
            .map_or(Ok(()), |(_, why)| Err(why.clone()))
    }

    /// A write of a document; returns at once. While a write of its path runs, it waits, in the
    /// place of the request that waited.
    pub fn push(&self, command: R::Cmd) {
        let keys = self.shared.keys;
        let Some(path) = (keys.queue)(&command) else {
            return self.shared.answer((self.shared.does)(command));
        };
        let mut paths = self.shared.lock();
        let queue = paths.entry(path.clone()).or_default();
        if queue.busy {
            let stands = u64::from((keys.write)(&command).is_some());
            match queue.waiting.pop_back() {
                Some((old, before)) if stands == 1 && (keys.write)(&old).is_some() => queue
                    .waiting
                    .push_back(((keys.replace)(old, command), before + 1)),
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
        let take = |job: &Mutex<Option<R::Cmd>>| job.lock().unwrap().take();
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
    #[cfg(any(test, feature = "testing"))]
    pub(in crate::runtime) fn idle(&self) -> bool {
        !self.shared.lock().values().any(|q| q.busy)
    }

    /// The commands that wait in the queue of `path`.
    #[cfg(any(test, feature = "testing"))]
    pub fn waiting(&self, path: &Path) -> usize {
        self.shared.lock().get(path).map_or(0, |q| q.waiting.len())
    }

    /// Waits until no write runs or waits, until `until`; true when none does.
    pub fn settle(&self, until: Option<Instant>) -> bool {
        let mut paths = self.shared.lock();
        while paths.values().any(|q| q.busy) {
            paths = match until {
                None => self.shared.ended.wait(paths).unwrap(),
                Some(end) if Instant::now() < end => {
                    self.shared
                        .ended
                        .wait_timeout(paths, end - Instant::now())
                        .unwrap()
                        .0
                }
                Some(_) => return false,
            };
        }
        true
    }
}

impl<R: Route> Shared<R> {
    fn lock(&self) -> MutexGuard<'_, Paths<R::Cmd>> {
        self.paths.lock().unwrap()
    }

    fn answer(&self, messages: Vec<R::Msg>) {
        messages
            .into_iter()
            .for_each(|msg| drop(self.results.send(msg)));
    }

    /// The writes of one path, one after the other, until none waits. The answers of a write go
    /// before the write counts as ended, so that a caller of `settle` or `wait_for` finds them.
    fn run(&self, first: R::Cmd) {
        let Some(path) = (self.keys.queue)(&first).cloned() else {
            return;
        };
        let stands = u64::from((self.keys.write)(&first).is_some());
        let mut next = Some((first, stands));
        while let Some((command, stands)) = next {
            let write = (self.keys.write)(&command).is_some();
            let last = self.lock().get(&path).map_or(0, |q| q.done) + stands;
            let number = |answer| (self.keys.numbered)(answer, last);
            let answers: Vec<_> = (self.does)(command).into_iter().map(number).collect();
            let failed = (self.keys.failure)(&path, &answers).filter(|_| write);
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
    ) -> Option<(R::Cmd, u64)> {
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
            self.told.send(writes_io::News::Ended {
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

#[cfg(test)]
#[path = "writer_tests.rs"]
mod tests;
