//! The news of the services as it enters the loop: a service answers with the news of its owner,
//! and the executor wraps it once into the message of the root (COMP-6, ADR 0043).
use super::Executor;
use crate::core::app::Msg;
use std::sync::Arc;
use tokio::sync::Notify;

impl Executor {
    /// Wakes the loop when a terminal printed.
    pub fn printed(&self) -> Arc<Notify> {
        self.services.borrow().printed()
    }

    /// The screens of the terminals that changed, as the news of the terminals in the message of
    /// the agent group.
    pub fn screens(&self) -> Option<Msg> {
        self.services.borrow_mut().screens().map(Msg::agent)
    }

    /// Wakes the loop when a service has messages.
    pub fn wake(&self) -> Arc<Notify> {
        self.services.borrow().wake()
    }

    /// The messages that the services have now: the news of the find panel and of the terminals,
    /// each wrapped once.
    pub fn service_messages(&self) -> Vec<Msg> {
        self.release();
        let (found, terms) = self.services.borrow_mut().poll();
        let found = found.into_iter().map(Msg::docs);
        found.chain(terms.map(Msg::agent)).collect()
    }
}
