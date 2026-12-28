//! The lane of the commands in order: one thread does them one by one (WRITE-1). The exit closes
//! the lane within one time limit (WRITE-7): a command that only gives an answer is not done at
//! the exit, and when one of them holds the thread, a thread of its own does the commands behind
//! it. A command that changes something and still runs at the limit is given up: its name comes
//! back for the message of the exit, and a file written in place keeps its backup (FAIL-7).
use std::collections::VecDeque;
use std::mem;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, mpsc};
use std::thread;
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};
use tokio::sync::Notify;

/// Does one command and sends its answer.
type Work<C> = Arc<dyn Fn(C) + Send + Sync>;

/// The exit looks this often whether the thread of the lane is still there.
const LOOK: Duration = Duration::from_millis(50);

/// What the user loses when a command is not done at the exit: its name for a message, or none
/// when the command only gives an answer (WRITE-7). The router gives it (`Route::change`), so the
/// lane matches no command of a pillar (PILLAR-18).
pub(in crate::runtime) type Change<C> = fn(&C) -> Option<&'static str>;

/// The path of the write of a document that a command is, which the router gives.
pub(in crate::runtime) type WriteOf<C> = fn(&C) -> Option<&PathBuf>;

/// The quit waits for a command, which the router tells (`Route::awaited`, WRITE-7).
pub(in crate::runtime) type Awaited<C> = fn(&C) -> bool;

struct State<C> {
    queue: VecDeque<C>,
    /// The thread does a command now: what the command changes (`Change`).
    running: Option<Option<&'static str>>,
    /// The command that the thread does is one that the quit waits for (`Awaited`).
    running_awaited: bool,
    /// The exit began: no new answer is read.
    closed: bool,
    /// The caller of the exit took the commands that waited: the thread does no more.
    taken: bool,
    /// The thread did each command and ended.
    ended: bool,
    /// The calls of `close` so far: a test lets a command go once the exit waits for it.
    #[cfg(test)]
    closes: usize,
}

impl<C> Default for State<C> {
    fn default() -> Self {
        Self {
            queue: VecDeque::new(),
            running: None,
            running_awaited: false,
            closed: false,
            taken: false,
            ended: false,
            #[cfg(test)]
            closes: 0,
        }
    }
}

struct Shared<C> {
    state: Mutex<State<C>>,
    changed: Condvar,
    /// What a command changes, which the router gives.
    change: Change<C>,
    /// The path of the write of a document that a command is, which the router gives.
    write_of: WriteOf<C>,
    /// The commands that the quit waits for, which the router gives.
    awaited: Awaited<C>,
    /// A command that the quit waits for ended: the loop looks again whether the quit waits
    /// (WRITE-7).
    change_ended: Arc<Notify>,
}

impl<C> Shared<C> {
    fn lock(&self) -> MutexGuard<'_, State<C>> {
        self.state.lock().unwrap()
    }

    /// The next command for the thread of the lane; none ends the thread.
    fn next(&self) -> Option<C> {
        let mut state = self.lock();
        state.running = None;
        if mem::take(&mut state.running_awaited) {
            self.change_ended.notify_one();
        }
        loop {
            if state.taken {
                return None;
            }
            if state.closed {
                state
                    .queue
                    .retain(|command| (self.change)(command).is_some());
            }
            if let Some(command) = state.queue.pop_front() {
                state.running = Some((self.change)(&command));
                state.running_awaited = (self.awaited)(&command);
                return Some(command);
            }
            if state.closed {
                state.ended = true;
                self.changed.notify_all();
                return None;
            }
            state = self.changed.wait(state).unwrap();
        }
    }
}

pub(in crate::runtime) struct Lane<C> {
    shared: Arc<Shared<C>>,
    work: Work<C>,
    worker: Option<JoinHandle<()>>,
}

impl<C: Send + 'static> Lane<C> {
    /// The lane whose thread does each command with `work`; `change` names what a command
    /// changes, for the exit, `write_of` the file of a write that never ran, and `awaited` whether the
    /// quit waits for a command.
    pub fn start(
        work: impl Fn(C) + Send + Sync + 'static,
        (change, awaited): (Change<C>, Awaited<C>),
        write_of: WriteOf<C>,
    ) -> Self {
        let shared = Arc::new(Shared {
            state: Mutex::default(),
            changed: Condvar::new(),
            change,
            write_of,
            awaited,
            change_ended: Arc::default(),
        });
        let work: Work<C> = Arc::new(work);
        let (theirs, does) = (Arc::clone(&shared), Arc::clone(&work));
        let worker = Builder::new().name("zendo-ordered".into()).spawn(move || {
            while let Some(command) = theirs.next() {
                does(command);
            }
        });
        Self {
            shared,
            work,
            worker: worker.ok(),
        }
    }

    /// One more command, behind the ones that wait.
    pub fn push(&self, command: C) {
        self.shared.lock().queue.push_back(command);
        self.shared.changed.notify_all();
    }

    /// The files of the writes that wait in the lane and never ran, as the router names them
    /// (`Route::unsent_of`): a command before them held the lane to the end of the exit (B4B-173).
    pub fn queued_writes(&self) -> Vec<PathBuf> {
        self.shared
            .lock()
            .queue
            .iter()
            .filter_map(|command| (self.shared.write_of)(command).cloned())
            .collect()
    }

    /// A command that the quit waits for waits in the lane or runs (WRITE-7).
    pub fn changes_wait(&self) -> bool {
        let state = self.shared.lock();
        state.running_awaited || state.queue.iter().any(self.shared.awaited)
    }

    /// Told each time a command that the quit waits for ended, also when no one waited for it.
    pub fn change_ended(&self) -> Arc<Notify> {
        Arc::clone(&self.shared.change_ended)
    }

    /// No command waits in the lane, and none runs.
    #[cfg(any(test, feature = "testing"))]
    pub(in crate::runtime) fn idle(&self) -> bool {
        let state = self.shared.lock();
        state.queue.is_empty() && state.running.is_none()
    }

    /// How often an exit called `close` so far, for a thread of a test.
    #[cfg(test)]
    pub(in crate::runtime) fn closes(&self) -> impl Fn() -> usize + Send + 'static {
        let shared = Arc::clone(&self.shared);
        move || shared.lock().closes
    }

    /// The thread of the lane is gone, by its end; in a test, also by a panic of a command.
    fn gone(&self) -> bool {
        self.worker.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// The exit: the commands that wait are done, within `limit`. After the limit, a command
    /// that only gives an answer holds the lane no more: a thread of its own does the commands
    /// behind it, within the same limit. When a command that changes something still runs at the
    /// limit, its name comes back for the message of the caller, and the program ends with no
    /// more wait: a file written in place keeps its backup name~~ (WRITE-7, FAIL-7).
    pub fn close(&mut self, limit: Duration) -> Option<&'static str> {
        let (shared, end) = (Arc::clone(&self.shared), Instant::now() + limit);
        let mut state = shared.lock();
        state.closed = true;
        #[cfg(test)]
        {
            state.closes += 1;
        }
        shared.changed.notify_all();
        while !state.ended && !self.gone() && Instant::now() < end {
            let wait = end.saturating_duration_since(Instant::now()).min(LOOK);
            state = shared.changed.wait_timeout(state, wait).unwrap().0;
        }
        match state.running.flatten() {
            _ if state.ended => {}
            Some(change) if !self.gone() => return Some(change),
            _ => return self.take_until(state, end),
        }
        drop(state);
        if let Some(worker) = self.worker.take() {
            worker.join().expect("the thread of the lane panicked");
        }
        None
    }

    /// The commands that the thread of the lane left, in their order, on a thread of their own
    /// that the exit waits for until `end` (S76-2): the name of the change that still runs then
    /// (S76-11).
    fn take_until(
        &mut self,
        mut state: MutexGuard<'_, State<C>>,
        end: Instant,
    ) -> Option<&'static str> {
        state.taken = true;
        let change = self.shared.change;
        let rest: Vec<C> = state
            .queue
            .drain(..)
            .filter(|command| change(command).is_some())
            .collect();
        drop(state);
        self.shared.changed.notify_all();
        // A thread that a command still holds is not waited for.
        self.worker = None;
        let running = Arc::new(Mutex::new(rest.first().and_then(change)));
        let (done, ended) = mpsc::channel();
        let (work, theirs) = (Arc::clone(&self.work), Arc::clone(&running));
        thread::spawn(move || {
            for command in rest {
                *theirs.lock().unwrap() = change(&command);
                work(command);
            }
            let _ = done.send(());
        });
        match ended.recv_timeout(end.saturating_duration_since(Instant::now())) {
            Ok(()) => None,
            Err(_) => *running.lock().unwrap(),
        }
    }
}

#[cfg(test)]
#[path = "lane_tests.rs"]
mod tests;
