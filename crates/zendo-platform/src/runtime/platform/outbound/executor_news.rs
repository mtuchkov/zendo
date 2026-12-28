//! The news of the services as it enters the loop: a service answers with the news of its owner,
//! and the executor wraps it once into the message of the root (COMP-6, ADR 0043).
use super::super::route::{Route, Serve};
use super::Executor;
use std::sync::Arc;
use std::time::Instant;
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

    /// A change in order waits or runs: a write of the config, a file operation, a write of a file
    /// of zendo; the quit waits for it (WRITE-7). A fact for the program, which decides.
    pub fn changes_wait(&self) -> bool {
        self.lane.changes_wait()
    }

    /// Wakes the loop when a change in order ended, so that a quit that waited for it ends with no
    /// delay (WRITE-7).
    pub fn change_ended(&self) -> Arc<Notify> {
        self.lane.change_ended()
    }

    /// The notice of the quit, once: each service takes no new work and finishes what it holds
    /// (WRITE-46).
    pub fn quit_notice(&self) {
        if !self.noticed.replace(true) {
            self.services.borrow_mut().quit();
        }
    }

    /// The programs and works of the services that still stop after the notice (WRITE-46); none
    /// before it.
    pub fn stopping(&self) -> usize {
        if !self.noticed.get() {
            return 0;
        }
        self.services.borrow_mut().stopping(Instant::now())
    }

    /// The messages that the services have now: the news of the find panel and of the terminals,
    /// each wrapped once.
    pub fn service_messages(&self) -> Vec<R::Msg> {
        self.release();
        self.services.borrow_mut().poll()
    }
}
