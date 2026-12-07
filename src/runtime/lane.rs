//! The lane of the commands in order: one thread does them one by one (WRITE-1). The exit closes
//! the lane within a time limit, and no command that changes something is lost for the limit
//! (WRITE-7): a command that only gives an answer is not done at the exit, and when one of them
//! holds the thread, the caller does the commands behind it.
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::core::app::{Cmd, Own};

/// Does one command and sends its answer.
type Work = Arc<dyn Fn(Cmd) + Send + Sync>;

/// The exit looks this often whether the thread of the lane is still there.
const LOOK: Duration = Duration::from_millis(50);

/// What the user loses when `command` is not done: its name for a message. None: the command
/// only gives an answer, and at the exit nobody reads the answer.
pub(super) fn change_of(command: &Cmd) -> Option<&'static str> {
    Some(match command {
        Cmd::LoadNotes { .. } | Cmd::LoadState { .. } | Cmd::LoadStructure { .. } | Cmd::ReadClipboard { .. } | Cmd::DroppedFiles { .. } => return None,
        Cmd::Write { file: Own::State, .. } => "the write of the state of zendo",
        Cmd::Write { file: Own::Logs, .. } => "the write of the undo history",
        Cmd::WriteNote { .. } | Cmd::NoteFollowed { .. } => "the write of a document",
        Cmd::Reconcile(_) => "the choice of a version of a document",
        Cmd::File(_) => "a file operation",
        Cmd::SetConfig { .. } | Cmd::WriteKeys { .. } => "the write of the config",
        Cmd::StopGroup { .. } | Cmd::Log(_) => "the signals of the quit",
        _ => "a command",
    })
}

#[derive(Default)]
struct State {
    queue: VecDeque<Cmd>,
    /// The thread does a command now: what the command changes (`change_of`).
    running: Option<Option<&'static str>>,
    /// The exit began: no new answer is read.
    closed: bool,
    /// The caller of the exit took the commands that waited: the thread does no more.
    taken: bool,
    /// The thread did each command and ended.
    ended: bool,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The next command for the thread of the lane; none ends the thread.
    fn next(&self) -> Option<Cmd> {
        let mut state = self.lock();
        state.running = None;
        loop {
            if state.taken {
                return None;
            }
            if state.closed {
                state.queue.retain(|command| change_of(command).is_some());
            }
            if let Some(command) = state.queue.pop_front() {
                state.running = Some(change_of(&command));
                return Some(command);
            }
            if state.closed {
                state.ended = true;
                self.changed.notify_all();
                return None;
            }
            state = self.changed.wait(state).unwrap_or_else(|e| e.into_inner());
        }
    }
}

pub(super) struct Lane {
    shared: Arc<Shared>,
    work: Work,
    worker: Option<JoinHandle<()>>,
}

impl Lane {
    pub fn start(work: impl Fn(Cmd) + Send + Sync + 'static) -> Self {
        let (shared, work): (Arc<Shared>, Work) = (Arc::default(), Arc::new(work));
        let (theirs, does) = (Arc::clone(&shared), Arc::clone(&work));
        let worker = std::thread::Builder::new().name("zendo-ordered".into()).spawn(move || {
            while let Some(command) = theirs.next() {
                does(command);
            }
        });
        Self { shared, work, worker: worker.ok() }
    }

    /// One more command, behind the ones that wait.
    pub fn push(&self, command: Cmd) {
        self.shared.lock().queue.push_back(command);
        self.shared.changed.notify_all();
    }

    /// The thread of the lane is gone, by its end or by a panic of a command.
    fn gone(&self) -> bool {
        self.worker.as_ref().is_none_or(JoinHandle::is_finished)
    }

    /// The exit: the commands that wait are done, within `limit`. After the limit, a command
    /// that only gives an answer holds the lane no more: this thread does the commands behind
    /// it. A command that changes something is not given up: its name comes back, and the
    /// caller tells the user and calls `wait`.
    pub fn close(&mut self, limit: Duration) -> Option<&'static str> {
        let (shared, end) = (Arc::clone(&self.shared), Instant::now() + limit);
        let mut state = shared.lock();
        state.closed = true;
        shared.changed.notify_all();
        while !state.ended && !self.gone() && Instant::now() < end {
            let wait = end.saturating_duration_since(Instant::now()).min(LOOK);
            state = shared.changed.wait_timeout(state, wait).unwrap_or_else(|e| e.into_inner()).0;
        }
        match state.running.flatten() {
            _ if state.ended => {}
            Some(change) if !self.gone() => return Some(change),
            _ => return self.take_until(state, end),
        }
        drop(state);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
        None
    }

    /// After `close` named a command: wait for the lane with no limit.
    pub fn wait(&mut self) {
        let shared = Arc::clone(&self.shared);
        let mut state = shared.lock();
        while !state.ended && !self.gone() {
            state = shared.changed.wait_timeout(state, LOOK).unwrap_or_else(|e| e.into_inner()).0;
        }
        self.take(state);
    }

    /// The commands that the thread of the lane left, in their order, on a thread of their own
    /// that the exit waits for until `end` (S76-2): the name of the change that still runs then.
    fn take_until(&mut self, mut state: MutexGuard<'_, State>, end: Instant) -> Option<&'static str> {
        state.taken = true;
        let rest: Vec<Cmd> = state.queue.drain(..).filter(|command| change_of(command).is_some()).collect();
        drop(state);
        self.shared.changed.notify_all();
        self.worker = None;
        let first = rest.first().and_then(change_of)?;
        let (done, ended) = std::sync::mpsc::channel();
        let work = Arc::clone(&self.work);
        std::thread::spawn(move || {
            rest.into_iter().for_each(|command| work(command));
            let _ = done.send(());
        });
        ended.recv_timeout(end.saturating_duration_since(Instant::now())).is_err().then_some(first)
    }

    /// This thread does the commands that the thread of the lane left, in their order.
    fn take(&mut self, mut state: MutexGuard<'_, State>) -> Option<&'static str> {
        state.taken = true;
        let rest: Vec<Cmd> = state.queue.drain(..).filter(|command| change_of(command).is_some()).collect();
        drop(state);
        self.shared.changed.notify_all();
        // A thread that a command still holds is not waited for.
        self.worker = None;
        rest.into_iter().for_each(|command| (self.work)(command));
        None
    }
}

#[cfg(test)]
#[path = "lane_tests.rs"]
mod tests;
