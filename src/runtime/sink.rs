//! The senders of the services, typed by the component that owns their answers (COMP-6, ADR
//! 0043): a service sends the answer of its owner, and its sink wraps the answer into the message
//! of the root once, as it enters the queue of the loop. The failure of a panic does not go this
//! way: the guard sends it into the queue itself (COMMAND-10).
use tokio::sync::mpsc::UnboundedSender;

use crate::core::app::Msg;

/// The sink of the answers `M` of one component into the queue of the loop.
pub struct Sink<M> {
    queue: UnboundedSender<Msg>,
    wrap: fn(M) -> Msg,
}

impl<M> Sink<M> {
    /// The sink into `queue` of the answers that `wrap` wraps into the message of the root.
    pub fn new(queue: &UnboundedSender<Msg>, wrap: fn(M) -> Msg) -> Self {
        Self {
            queue: queue.clone(),
            wrap,
        }
    }

    /// The answer goes into the queue of the loop; false when the loop is gone and no one reads
    /// it.
    pub fn send(&self, answer: M) -> bool {
        self.queue.send((self.wrap)(answer)).is_ok()
    }

    /// The loop is gone: a source that tells into this sink ends.
    pub fn is_closed(&self) -> bool {
        self.queue.is_closed()
    }
}

/// A clone sends into the same queue, with the same wrap; the answer need not be `Clone`.
impl<M> Clone for Sink<M> {
    fn clone(&self) -> Self {
        Self {
            queue: self.queue.clone(),
            wrap: self.wrap,
        }
    }
}

#[cfg(test)]
#[path = "sink_tests.rs"]
mod tests;
