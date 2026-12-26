//! The hooks of the tests in the source of the tree (ADR 0049): the rounds that a source began,
//! and the holds of a test on the scans of a root, where the scans wait until the test opens them.
//! Only the tests turn them on; they name std only. The tests of the runtime reach `hold` and
//! `Hold` through `tree_watch`; the rest stays in the crate.
use crate::core::shared::tree::Scan;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// The longest wait of a scan for its hold, twice the `WITHIN` of the tests.
const HELD_AT_MOST: Duration = Duration::from_secs(60);

/// A gate that a test opens once: each wait for it ends then.
#[derive(Default)]
pub(crate) struct Signal {
    open: Mutex<bool>,
    opened: Condvar,
}

impl Signal {
    /// The gate opens.
    pub(crate) fn set(&self) {
        *self.open.lock().unwrap() = true;
        self.opened.notify_all();
    }

    /// Waits until the gate opens, at most `wait`: true when it opened.
    pub(crate) fn set_within(&self, wait: Duration) -> bool {
        let open = self.open.lock().unwrap();
        let (open, _) = self
            .opened
            .wait_timeout_while(open, wait, |open| !*open)
            .unwrap();
        *open
    }
}

/// The rounds of the sources of the tree so far, by their roots: a test counts the steps of its
/// source.
static ROUNDS: Mutex<Vec<(PathBuf, usize)>> = Mutex::new(Vec::new());

/// A source of the tree of `root` begins a round.
pub(crate) fn round(root: &Path) {
    let mut rounds = ROUNDS.lock().unwrap();
    match rounds.iter_mut().find(|(known, _)| known == root) {
        Some((_, count)) => *count += 1,
        None => rounds.push((root.to_path_buf(), 1)),
    }
}

/// The rounds that the source of the tree of `root` began so far.
#[cfg(test)]
pub(crate) fn rounds(root: &Path) -> usize {
    ROUNDS
        .lock()
        .unwrap()
        .iter()
        .find(|(known, _)| known == root)
        .map_or(0, |(_, count)| *count)
}

/// The gates of the scans of the tree that tests hold, by their roots.
pub(crate) type Gate = Arc<Signal>;
pub(crate) static HOLDS: Mutex<Vec<(PathBuf, Gate)>> = Mutex::new(Vec::new());

/// The hold of a test on the scans of the tree of a root, of the source and of the command: they
/// wait until it opens, and the answer of a scan comes at a point that the test knows. It opens
/// and ends when it goes, also when the test fails before it opens it.
pub struct Hold {
    root: PathBuf,
    pub(crate) gate: Gate,
}

impl Hold {
    /// The scans of the root go on.
    pub fn open(&self) {
        self.gate.set();
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        self.gate.set();
        let mut holds = HOLDS.lock().unwrap();
        holds.retain(|(known, gate)| *known != self.root || !Arc::ptr_eq(gate, &self.gate));
    }
}

/// Holds each scan of the tree of `root` until the hold opens or goes.
pub fn hold(root: &Path) -> Hold {
    let gate = Gate::default();
    let mut holds = HOLDS.lock().unwrap();
    holds.retain(|(known, _)| known != root);
    holds.push((root.to_path_buf(), Gate::clone(&gate)));
    Hold {
        root: root.to_path_buf(),
        gate,
    }
}

/// The scan `scan` waits while a test holds the scans of its root, at most twice `WITHIN`, so that
/// a test that never opens its gate ends, and fails.
pub(crate) fn held(scan: &Scan) {
    let gate = HOLDS
        .lock()
        .unwrap()
        .iter()
        .find(|(known, _)| *known == scan.root)
        .map(|(_, gate)| Gate::clone(gate));
    if let Some(gate) = gate {
        let _ = gate.set_within(HELD_AT_MOST);
    }
}
