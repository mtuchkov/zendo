//! The abort handles of the tasks that answer a request with a ticket (TICKET-8): the executor
//! keeps one for each such task while it waits or runs, and a cancel of the core (TICKET-6,
//! TICKET-7) sets it. A task whose handle is set before it starts does not start. A task that
//! already runs is not stopped in its middle: a blocking call has no point where it waits, so it
//! runs to its end, unless it reads `stopped` between its steps (TICKET-10), and its answer is
//! dropped. The ticket keeps the screen right in each case; the abort only saves work (TICKET-3).
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::core::app;
use crate::core::app::{Cmd, Task, Ticket};
use std::cell::RefCell;

type Key = (Task, Ticket);

/// The handles of the tasks that wait or run, by their field and ticket.
#[derive(Clone, Default)]
pub(in crate::runtime) struct Aborts(Arc<Mutex<HashMap<Key, Arc<AtomicBool>>>>);

/// The abort handle of one task: it leaves the table when the task ends.
pub(in crate::runtime) struct Handle {
    key: Key,
    flag: Arc<AtomicBool>,
    table: Aborts,
}

impl Aborts {
    fn lock(&self) -> MutexGuard<'_, HashMap<Key, Arc<AtomicBool>>> {
        self.0.lock().unwrap()
    }

    /// A command with a ticket gets its handle when it goes to the runtime.
    pub(in crate::runtime) fn keep(&self, command: &Cmd) {
        if let Some(key) = command.task() {
            self.lock().insert(key, Arc::default());
        }
    }

    /// The handle of the task of `command`, when it starts; none for a command with no ticket.
    pub(in crate::runtime) fn take(&self, command: &Cmd) -> Option<Handle> {
        let key = command.task()?;
        let flag = Arc::clone(self.lock().entry(key).or_default());
        Some(Handle {
            key,
            flag,
            table: self.clone(),
        })
    }

    /// The core cancelled the request `ticket` of `task`: its task does not start, or its answer
    /// is dropped.
    pub(in crate::runtime) fn abort(&self, task: Task, ticket: Ticket) {
        if let Some(flag) = self.lock().get(&(task, ticket)) {
            flag.store(true, Ordering::SeqCst);
        }
    }

    /// The tasks that wait or run, for a test.
    #[cfg(test)]
    pub(in crate::runtime) fn len(&self) -> usize {
        self.lock().len()
    }
}

impl Handle {
    pub(in crate::runtime) fn aborted(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        let mut table = self.table.lock();
        if table
            .get(&self.key)
            .is_some_and(|flag| Arc::ptr_eq(flag, &self.flag))
        {
            table.remove(&self.key);
        }
    }
}

/// Does `command` unless its task was aborted, and gives its answer unless it was aborted while
/// it ran (TICKET-8).
pub(in crate::runtime) fn unless_aborted(
    aborts: &Aborts,
    command: Cmd,
    does: impl FnOnce(Cmd) -> Vec<app::Msg>,
) -> Vec<app::Msg> {
    let handle = aborts.take(&command);
    if handle.as_ref().is_some_and(Handle::aborted) {
        return Vec::new();
    }
    let answer = running(
        handle.as_ref().map(|handle| Arc::clone(&handle.flag)),
        || does(command),
    );
    if handle.as_ref().is_some_and(Handle::aborted) {
        Vec::new()
    } else {
        answer
    }
}

thread_local! {
    /// The abort handle of the task that runs on this thread.
    static RUNNING: RefCell<Option<Arc<AtomicBool>>> = const { RefCell::new(None) };
}

/// Runs `work` with `flag` as the abort handle of the task of this thread, which `stopped` reads.
pub(in crate::runtime) fn running<T>(flag: Option<Arc<AtomicBool>>, work: impl FnOnce() -> T) -> T {
    let before = RUNNING.with(|running| running.replace(flag));
    let result = work();
    RUNNING.with(|running| running.replace(before));
    result
}

/// Whether the core cancelled the task that runs on this thread: a long call stops between its
/// steps (TICKET-10, A6W-21).
pub(in crate::runtime) fn stopped() -> bool {
    RUNNING.with(|running| {
        running
            .borrow()
            .as_ref()
            .is_some_and(|flag| flag.load(Ordering::SeqCst))
    })
}
