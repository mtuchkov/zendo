//! The abort handles of the tasks that answer a request with a ticket (TICKET-8): the executor
//! keeps one for each such task while it waits or runs, and a cancel of the core (TICKET-6,
//! TICKET-7) sets it. A task whose handle is set before it starts does not start. A task that
//! already runs is not stopped in its middle: a blocking call has no point where it waits, so it
//! runs to its end, unless it reads `stopped` between its steps (TICKET-10), and its answer is
//! dropped. The ticket keeps the screen right in each case; the abort only saves work (TICKET-3).
//! The router gives the key of a task, its field and its ticket, which stay inside the command of
//! its pillar (TICKET-1): the table names no command (PILLAR-18).
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use std::cell::RefCell;

/// The handles of the tasks that wait or run, by their key `K`.
pub(in crate::runtime) struct Aborts<K>(Arc<Mutex<HashMap<K, Arc<AtomicBool>>>>);

impl<K> Clone for Aborts<K> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

impl<K> Default for Aborts<K> {
    fn default() -> Self {
        Self(Arc::default())
    }
}

/// The abort handle of one task: it leaves the table when the task ends.
pub(in crate::runtime) struct Handle<K: Copy + Eq + Hash> {
    key: K,
    flag: Arc<AtomicBool>,
    table: Aborts<K>,
}

impl<K: Copy + Eq + Hash> Aborts<K> {
    fn lock(&self) -> MutexGuard<'_, HashMap<K, Arc<AtomicBool>>> {
        self.0.lock().unwrap()
    }

    /// A command with a ticket, whose key is `key`, gets its handle when it goes to the runtime.
    pub(in crate::runtime) fn keep(&self, key: Option<K>) {
        if let Some(key) = key {
            self.lock().insert(key, Arc::default());
        }
    }

    /// The handle of the task `key` of a command, when it starts; none for a command with no
    /// ticket.
    pub(in crate::runtime) fn take(&self, key: Option<K>) -> Option<Handle<K>> {
        let key = key?;
        let flag = Arc::clone(self.lock().entry(key).or_default());
        Some(Handle {
            key,
            flag,
            table: self.clone(),
        })
    }

    /// The core cancelled the request `key`: its task does not start, or its answer is dropped.
    pub(in crate::runtime) fn abort(&self, key: K) {
        if let Some(flag) = self.lock().get(&key) {
            flag.store(true, Ordering::SeqCst);
        }
    }

    /// The tasks that wait or run, for a test.
    #[cfg(test)]
    pub(in crate::runtime) fn len(&self) -> usize {
        self.lock().len()
    }
}

impl<K: Copy + Eq + Hash> Handle<K> {
    pub(in crate::runtime) fn aborted(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }
}

impl<K: Copy + Eq + Hash> Drop for Handle<K> {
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

/// Does `command`, whose task has the key `key`, unless its task was aborted, and gives its answer
/// unless it was aborted while it ran (TICKET-8).
pub(in crate::runtime) fn unless_aborted<K: Copy + Eq + Hash, C, M>(
    aborts: &Aborts<K>,
    (command, key): (C, Option<K>),
    does: impl FnOnce(C) -> Vec<M>,
) -> Vec<M> {
    let handle = aborts.take(key);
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
