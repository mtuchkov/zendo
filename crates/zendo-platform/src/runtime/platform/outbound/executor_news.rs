//! The news of the services as it enters the loop: a service answers with the news of its owner,
//! and the executor wraps it once into the message of the root (COMP-6, ADR 0043).
use super::super::route::{Route, Serve};
use super::Executor;
use std::sync::Arc;
use tokio::sync::Notify;

impl<R: Route> Executor<R> {
    /// Wakes the loop when a terminal printed.
    pub fn printed(&self) -> Arc<Notify> {
        self.services.borrow().printed()
    }

    /// The screens of the terminals that changed, as the news of the terminals in the message of
    /// the agent group.
    pub fn screens(&self) -> Option<R::Msg> {
        self.services.borrow_mut().screens()
    }

    /// Wakes the loop when a service has messages.
    pub fn wake(&self) -> Arc<Notify> {
        self.services.borrow().wake()
    }

    /// The messages that the services have now: the news of the find panel and of the terminals,
    /// each wrapped once.
    pub fn service_messages(&self) -> Vec<R::Msg> {
        self.release();
        self.services.borrow_mut().poll()
    }
}
