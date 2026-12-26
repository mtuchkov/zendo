//! The hooks of the tests of the executor of the app (ADR 0049): an agent of a test, slow
//! services and held looks, over the services and the sources that the executor of the platform
//! gives a test.
use crate::agent::AgentHandle;
use crate::core::shared::disk::{Look, Seen};
use crate::runtime::Executor;
use crate::runtime::docs::find;
use crate::runtime::platform::sources::Sources;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use zendo_test_support::testing::waits::{self, Signal};

/// The hooks of a test on the executor of the app.
pub(crate) trait Hooks {
    /// The agent of a test: its commands go to the test.
    fn adopt_agent(&self, handle: AgentHandle);
    /// The look at the disk and the walk of the find panel of a test: slow services.
    fn slow_services(&self, look: fn(&Look) -> Seen, walk: find::Walk);
    /// Each look of the core waits until the hold that comes back opens (`HeldLooks`).
    fn hold_looks(&self) -> Arc<HeldLooks>;
}

impl Hooks for Executor {
    fn adopt_agent(&self, handle: AgentHandle) {
        self.services_mut()
            .adopt_agent(handle, mpsc::unbounded_channel().1);
    }

    fn slow_services(&self, look: fn(&Look) -> Seen, walk: find::Walk) {
        self.sources_mut().set_look(look);
        self.services_mut().walk = walk;
    }

    fn hold_looks(&self) -> Arc<HeldLooks> {
        HeldLooks::hold(&mut self.sources_mut())
    }
}

/// The hold of a test on the looks of the core of one `Sources`: each waits until the hold opens,
/// at most twice `WITHIN`, so that a test that never opens it ends, and fails; then the hold
/// keeps whether the look sent its fact to the core.
#[derive(Default)]
pub(crate) struct HeldLooks {
    gate: Signal,
    sent: Mutex<Vec<bool>>,
}

impl HeldLooks {
    /// Each look of the core of `sources` waits until the hold that comes back opens.
    pub(crate) fn hold<S>(sources: &mut Sources<S>) -> Arc<Self> {
        let held = Arc::new(Self::default());
        let theirs = Arc::clone(&held);
        sources.hold_looks(Arc::new(move |tell| theirs.around(tell)));
        held
    }

    /// The looks of the core go on.
    pub(crate) fn open(&self) {
        self.gate.set();
    }

    /// Whether each of the first `n` looks of the core that ended sent its fact, once they ended.
    pub(crate) fn sent(&self, n: usize) -> Vec<bool> {
        let sent = || self.sent.lock().unwrap().clone();
        waits::wait_until("the looks of the core end", || sent().len() >= n);
        sent()
    }

    /// The look `tell` after the hold opens; the hold keeps whether it sent its fact.
    fn around(&self, tell: &dyn Fn() -> bool) -> bool {
        let _ = self.gate.set_within(waits::WITHIN * 2);
        let sent = tell();
        self.sent.lock().unwrap().push(sent);
        sent
    }
}
