//! The hooks of the tests in the source of the tree: the rounds that a source began, and the holds
//! of a test on the scans of a root, where the scans wait until the test opens them.
use crate::core::shared::tree::Scan;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use zendo_test_support::testing::waits;
use zendo_test_support::testing::waits::Signal;

/// The rounds of the sources of the tree so far, by their roots: a test counts the steps of its
/// source.
static ROUNDS: Mutex<Vec<(PathBuf, usize)>> = Mutex::new(Vec::new());

/// A source of the tree of `root` begins a round.
pub(in crate::runtime) fn round(root: &Path) {
    let mut rounds = ROUNDS.lock().unwrap();
    match rounds.iter_mut().find(|(known, _)| known == root) {
        Some((_, count)) => *count += 1,
        None => rounds.push((root.to_path_buf(), 1)),
    }
}

/// The rounds that the source of the tree of `root` began so far.
pub(crate) fn rounds(root: &Path) -> usize {
    ROUNDS
        .lock()
        .unwrap()
        .iter()
        .find(|(known, _)| known == root)
        .map_or(0, |(_, count)| *count)
}

/// The gates of the scans of the tree that tests hold, by their roots.
pub(in crate::runtime) type Gate = Arc<Signal>;
pub(in crate::runtime) static HOLDS: Mutex<Vec<(PathBuf, Gate)>> = Mutex::new(Vec::new());

/// The hold of a test on the scans of the tree of a root, of the source and of the command: they
/// wait until it opens, and the answer of a scan comes at a point that the test knows. It opens
/// and ends when it goes, also when the test fails before it opens it.
pub(crate) struct Hold {
    root: PathBuf,
    pub(in crate::runtime) gate: Gate,
}

impl Hold {
    /// The scans of the root go on.
    pub(crate) fn open(&self) {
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
pub(crate) fn hold(root: &Path) -> Hold {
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
pub(in crate::runtime) fn held(scan: &Scan) {
    let gate = HOLDS
        .lock()
        .unwrap()
        .iter()
        .find(|(known, _)| *known == scan.root)
        .map(|(_, gate)| Gate::clone(gate));
    if let Some(gate) = gate {
        let _ = gate.set_within(waits::WITHIN * 2);
    }
}
