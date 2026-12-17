//! The process group of a language server (ADR 0037): the group ends with the task of the server,
//! also when tokio drops the task, and `end_all` ends each group at the exit of zendo.

use crate::procs;
use std::collections::BTreeSet;
use std::mem;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The process group of a server: its drop ends the group, also when tokio drops the task, where
/// `kill_on_drop` ends only the server itself.
pub(super) struct Group(Option<u32>);

/// The groups of the servers of this process that run, for `end_all`; after `end_all` the registry
/// is closed, and a group that a start makes later ends at once.
struct Groups {
    closed: bool,
    pids: BTreeSet<u32>,
}

static GROUPS: Mutex<Groups> = Mutex::new(Groups {
    closed: false,
    pids: BTreeSet::new(),
});

fn groups() -> MutexGuard<'static, Groups> {
    GROUPS.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Group {
    pub(super) fn of(pid: Option<u32>) -> Group {
        let mut all = groups();
        if all.closed {
            drop(all);
            pid.into_iter().for_each(|pid| {
                procs::stop(pid, true);
            });
            return Group(None);
        }
        all.pids.extend(pid);
        Group(pid)
    }

    /// Ends the group now; the drop then does nothing.
    pub(super) fn end(&mut self) {
        if let Some(pid) = self.0.take() {
            groups().pids.remove(&pid);
            procs::stop(pid, true);
        }
    }
}

/// Ends the group of each server of this process that runs, by force, and closes the registry: a
/// server that starts after it ends at once.
pub(crate) fn end_all() {
    let pids = {
        let mut all = groups();
        all.closed = true;
        mem::take(&mut all.pids)
    };
    pids.into_iter().for_each(|pid| {
        procs::stop(pid, true);
    });
}

impl Drop for Group {
    fn drop(&mut self) {
        self.end();
    }
}
