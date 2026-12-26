//! The hooks of the tests of the executor of the app (ADR 0049): an executor whose services the
//! test gives at the start, with an agent of a test or slow services, and the held looks of its
//! sources.
use crate::agent::AgentHandle;
use crate::core::app::{Cmd, Msg};
use crate::core::shared::disk::{Look, Seen};
use crate::runtime::docs::find;
use crate::runtime::perform::Context;
use crate::runtime::platform::route::Route;
use crate::runtime::services::Services;
use crate::runtime::{Executor, Router};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::{self, UnboundedSender};
use zendo_test_support::testing::waits::{self, Signal};

/// The work of each command of a test.
type Perform = fn(Cmd, &Context) -> Vec<Msg>;

/// The executor of a test that does each command with `perform`, with the services of the app
/// that `serve` changes before the executor starts.
fn start_serving(
    perform: Perform,
    results: UnboundedSender<Msg>,
    serve: impl FnOnce(&mut Services),
) -> Executor {
    let context = Context::default();
    let mut services = Router::services(results.clone(), &context);
    serve(&mut services);
    Executor::start_serving(perform, context, results, services)
}

/// The executor of a test with the agent `handle`: its commands go to the test.
pub(crate) fn start_with_agent(
    perform: Perform,
    results: UnboundedSender<Msg>,
    handle: AgentHandle,
) -> Executor {
    start_serving(perform, results, |services| {
        services.adopt_agent(handle, mpsc::unbounded_channel().1);
    })
}

/// The executor of a test with slow services: the look at the disk `look` and the walk of the
/// find panel `walk`.
pub(crate) fn start_slow(
    perform: Perform,
    results: UnboundedSender<Msg>,
    (look, walk): (fn(&Look) -> Seen, find::Walk),
) -> Executor {
    let executor = start_serving(perform, results, |services| services.walk = walk);
    executor.set_look(look);
    executor
}

/// The hold of a test on the looks of the core of one executor: each waits until the hold opens,
/// at most twice `WITHIN`, so that a test that never opens it ends, and fails; then the hold
/// keeps whether the look sent its fact to the core.
#[derive(Default)]
pub(crate) struct HeldLooks {
    gate: Signal,
    sent: Mutex<Vec<bool>>,
}

impl HeldLooks {
    /// Each look of the core of `executor` waits until the hold that comes back opens.
    pub(crate) fn hold(executor: &Executor) -> Arc<Self> {
        let held = Arc::new(Self::default());
        let theirs = Arc::clone(&held);
        executor.hold_looks(Arc::new(move |tell| theirs.around(tell)));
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
