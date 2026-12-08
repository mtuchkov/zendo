//! The abort handles of the tasks that answer a request with a ticket (TICKET-8): the executor
//! keeps one for each such task while it waits or runs, and a cancel of the core (TICKET-6,
//! TICKET-7) sets it. A task whose handle is set before it starts does not start. A task that
//! already runs is not stopped in its middle: a blocking call has no point where it waits, so it
//! runs to its end, and its answer is dropped. The ticket keeps the screen right in each case; the
//! abort only saves work (TICKET-3).
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::core::app::{Cmd, Task, Ticket};

type Key = (Task, Ticket);

/// The handles of the tasks that wait or run, by their field and ticket.
#[derive(Clone, Default)]
pub(super) struct Aborts(Arc<Mutex<HashMap<Key, Arc<AtomicBool>>>>);

/// The abort handle of one task: it leaves the table when the task ends.
pub(super) struct Handle {
    key: Key,
    flag: Arc<AtomicBool>,
    table: Aborts,
}

impl Aborts {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<Key, Arc<AtomicBool>>> {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// A command with a ticket gets its handle when it goes to the runtime.
    pub(super) fn keep(&self, command: &Cmd) {
        if let Some(key) = command.task() {
            self.lock().insert(key, Arc::default());
        }
    }

    /// The handle of the task of `command`, when it starts; none for a command with no ticket.
    pub(super) fn take(&self, command: &Cmd) -> Option<Handle> {
        let key = command.task()?;
        let flag = Arc::clone(self.lock().entry(key).or_default());
        Some(Handle { key, flag, table: self.clone() })
    }

    /// The core cancelled the request `ticket` of `task`: its task does not start, or its answer
    /// is dropped.
    pub(super) fn abort(&self, task: Task, ticket: Ticket) {
        if let Some(flag) = self.lock().get(&(task, ticket)) {
            flag.store(true, Ordering::SeqCst);
        }
    }

    /// The tasks that wait or run, for a test.
    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.lock().len()
    }
}

impl Handle {
    pub(super) fn aborted(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        let mut table = self.table.lock();
        if table.get(&self.key).is_some_and(|flag| Arc::ptr_eq(flag, &self.flag)) {
            table.remove(&self.key);
        }
    }
}

/// Does `command` unless its task was aborted, and gives its answer unless it was aborted while
/// it ran (TICKET-8).
pub(super) fn unless_aborted(aborts: &Aborts, command: Cmd, does: impl FnOnce(Cmd) -> Vec<crate::core::app::Msg>) -> Vec<crate::core::app::Msg> {
    let handle = aborts.take(&command);
    if handle.as_ref().is_some_and(Handle::aborted) {
        return Vec::new();
    }
    let answer = does(command);
    if handle.as_ref().is_some_and(Handle::aborted) { Vec::new() } else { answer }
}
