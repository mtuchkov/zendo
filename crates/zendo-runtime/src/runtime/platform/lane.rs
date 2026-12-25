//! The lane of the commands in order: one thread does them one by one (WRITE-1). The exit closes
//! the lane within one time limit (WRITE-7): a command that only gives an answer is not done at
//! the exit, and when one of them holds the thread, a thread of its own does the commands behind
//! it. A command that changes something and still runs at the limit is given up: its name comes
//! back for the message of the exit, and a file written in place keeps its backup (FAIL-7).
use crate::core::app::{Cmd, Own, SafeCmd};
use crate::core::screen::rekey;
use crate::core::shared::library_io;
use crate::core::shared::tree_io;
use crate::core::{agent, docs};
use crate::runtime::platform::writer;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, mpsc};
use std::thread;
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};
use zendo_core::core::shared::agent::ChatAsk as ChatCmd;

/// Does one command and sends its answer.
type Work = Arc<dyn Fn(Cmd) + Send + Sync>;

/// The exit looks this often whether the thread of the lane is still there.
const LOOK: Duration = Duration::from_millis(50);

/// What the user loses when `command` is not done: its name for a message. None: the command
/// only gives an answer, and at the exit nobody reads the answer.
pub(in crate::runtime) fn change_of(command: &Cmd) -> Option<&'static str> {
    Some(match command {
        Cmd::Docs(docs::Cmd::Library(library_io::Cmd::LoadNotes { .. }))
        | Cmd::LoadState { .. }
        | Cmd::Docs(docs::Cmd::Tree(tree_io::Cmd::LoadStructure { .. }))
        | Cmd::ReadClipboard { .. }
        | Cmd::Agent(agent::Cmd::ChatInput(ChatCmd::DroppedFiles { .. })) => {
            return None;
        }
        Cmd::Write {
            file: Own::State, ..
        } => "the write of the state of zendo",
        Cmd::Write {
            file: Own::Logs, ..
        } => "the write of the undo history",
        Cmd::Docs(docs::Cmd::Writes(_)) | Cmd::Safe(SafeCmd::NoteFollowed { .. }) => {
            "the write of a document"
        }
        Cmd::Docs(docs::Cmd::Conflicts(_)) => "the choice of a version of a document",
        Cmd::File(_) => "a file operation",
        Cmd::SetConfig { .. }
        | Cmd::Rekey {
            ask: rekey::Cmd::Write { .. },
            ..
        } => "the write of the config",
        Cmd::Agent(agent::Cmd::Stop { .. } | agent::Cmd::Log(_)) => "the signals of the quit",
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
    /// The calls of `close` so far: a test lets a command go once the exit waits for it.
    #[cfg(test)]
    closes: usize,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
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
            state = self.changed.wait(state).unwrap();
        }
    }
}

pub(in crate::runtime) struct Lane {
    shared: Arc<Shared>,
    work: Work,
    worker: Option<JoinHandle<()>>,
}

impl Lane {
    pub fn start(work: impl Fn(Cmd) + Send + Sync + 'static) -> Self {
        let (shared, work): (Arc<Shared>, Work) = (Arc::default(), Arc::new(work));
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
    pub fn push(&self, command: Cmd) {
        self.shared.lock().queue.push_back(command);
        self.shared.changed.notify_all();
    }

    /// The documents of the writes that wait in the lane and never went to the writer: a command
    /// before them held the lane to the end of the exit (B4B-173).
    pub fn queued_writes(&self) -> Vec<PathBuf> {
        self.shared
            .lock()
            .queue
            .iter()
            .filter_map(|command| writer::write_path(command).cloned())
            .collect()
    }

    /// No command waits in the lane, and none runs.
    #[cfg(test)]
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
        mut state: MutexGuard<'_, State>,
        end: Instant,
    ) -> Option<&'static str> {
        state.taken = true;
        let rest: Vec<Cmd> = state
            .queue
            .drain(..)
            .filter(|command| change_of(command).is_some())
            .collect();
        drop(state);
        self.shared.changed.notify_all();
        // A thread that a command still holds is not waited for.
        self.worker = None;
        let running = Arc::new(Mutex::new(rest.first().and_then(change_of)));
        let (done, ended) = mpsc::channel();
        let (work, theirs) = (Arc::clone(&self.work), Arc::clone(&running));
        thread::spawn(move || {
            for command in rest {
                *theirs.lock().unwrap() = change_of(&command);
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
