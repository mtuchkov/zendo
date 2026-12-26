//! The hooks of the tests of the executor of the app: an agent of a test, slow services and held
//! looks, over the services and the sources of the app.
use super::Executor;
use crate::agent::AgentHandle;
use crate::core::shared::disk::{Look, Seen};
use crate::runtime::Router;
use crate::runtime::docs::find;
use std::sync::Arc;
use tokio::sync::mpsc;

impl Executor<Router> {
    /// The agent of a test: its commands go to the test.
    pub(crate) fn adopt_agent(&self, handle: AgentHandle) {
        self.services
            .borrow_mut()
            .adopt_agent(handle, mpsc::unbounded_channel().1);
    }

    /// The look at the disk and the walk of the find panel of a test: slow services.
    pub(crate) fn slow_services(&self, look: fn(&Look) -> Seen, walk: find::Walk) {
        self.sources.borrow_mut().set_look(look);
        self.services.borrow_mut().walk = walk;
    }

    /// Each look of the core waits until the gate that comes back opens (`Sources::hold_looks`).
    pub(crate) fn hold_looks(&self) -> Arc<super::super::sources::HeldLooks> {
        self.sources.borrow_mut().hold_looks()
    }
}
