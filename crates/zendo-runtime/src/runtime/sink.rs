//! The senders of the services, typed by the component that owns their answers (COMP-6, ADR
//! 0043): a service sends the answer of its owner, and its sink wraps the answer into the message
//! of the root once, as it enters the queue of the loop. The type of the answer names its wrap
//! (`Owned`), so a sink cannot carry the wrap of another owner. A mechanism of the platform sees a
//! sink as its `Outlet`, and names no owner (PILLAR-18).
//!
//! A message of the root is no answer of an owner, and a sink takes no wrap of its own; neither
//! compiles:
//!
//! ```compile_fail,E0277
//! use zendo_core::core::app::Msg;
//! use zendo_runtime::runtime::sink::Sink;
//!
//! let (queue, _loop_end) = tokio::sync::mpsc::unbounded_channel::<Msg>();
//! let _ = Sink::<Msg>::new(&queue);
//! ```
//!
//! ```compile_fail,E0061
//! use zendo_core::core::{app::Msg, media::music};
//! use zendo_runtime::runtime::sink::Sink;
//!
//! let (queue, _loop_end) = tokio::sync::mpsc::unbounded_channel::<Msg>();
//! let _ = Sink::<music::Msg>::new(&queue, |_| Msg::Tick);
//! ```
//!
//! The answer of the music goes to the music, through its group:
//!
//! ```
//! use zendo_core::core::app::Msg;
//! use zendo_core::core::media::{self, music};
//! use zendo_runtime::runtime::sink::Sink;
//!
//! let (queue, mut loop_end) = tokio::sync::mpsc::unbounded_channel::<Msg>();
//! Sink::<music::Msg>::new(&queue).send(music::Msg::Output(true));
//! assert!(matches!(loop_end.try_recv(), Ok(Msg::Sound(media::Msg::Music(music::Msg::Output(true))))));
//! ```
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;
use zendo_core::core::shared::board::BoardNews;
use zendo_core::core::shared::library_io;
use zendo_core::core::shared::session::TermNews;
use zendo_core::core::shared::tree_io;
use zendo_core::core::shared::writes_io;

use crate::core::agent;
use crate::core::app::Msg;
use crate::core::codenav;
use crate::core::machine::{syntax_ask, version, watch_limit};
use crate::core::media::music;
use crate::core::screen::{copies, pointer, status};
use crate::core::shared::agent::Event;
use crate::core::shared::watches::{WatchFailed, WatchStop};
use crate::runtime::platform::outlet::Outlet;

/// The answer of one component, which goes into the message of the root by the one route of its
/// type (COMP-5, COMP-6). Only this module gives the route of a type.
pub trait Owned: sealed::Sealed + Sized {
    fn wrap(self) -> Msg;
}

mod sealed {
    pub trait Sealed {}
}

/// Each answer that a sink carries, with the variant of the root, or the parent group, that
/// gives it to its owner.
macro_rules! owned {
    ($($answer:ty => $wrap:expr),* $(,)?) => {$(
        impl sealed::Sealed for $answer {}
        impl Owned for $answer {
            fn wrap(self) -> Msg {
                $wrap(self)
            }
        }
    )*};
}

owned! {
    music::Msg => Msg::sound,
    status::Msg => Msg::Status,
    WatchStop => |fact| Msg::WatchLimit(watch_limit::Msg::Heard(fact)),
    WatchFailed => |fact| Msg::Status(status::Msg::Watch(fact)),
    syntax_ask::Msg => Msg::Syntax,
    copies::Msg => Msg::Copies,
    version::Msg => Msg::Version,
    codenav::News => Msg::code,
    pointer::Msg => Msg::Mouse,
    library_io::News => Msg::docs,
    tree_io::News => Msg::docs,
    writes_io::News => Msg::docs,
    agent::Scan => Msg::agent,
    agent::NotSent => Msg::agent,
    BoardNews => Msg::agent,
    TermNews => Msg::agent,
    Event => Msg::agent,
}

/// The sink of the answers `M` of one component into the queue of the loop.
pub struct Sink<M> {
    queue: UnboundedSender<Msg>,
    owner: fn(M) -> Msg,
}

impl<M: Owned> Sink<M> {
    /// The sink into `queue` of the answers of the owner of `M`.
    pub fn new(queue: &UnboundedSender<Msg>) -> Self {
        Self {
            queue: queue.clone(),
            owner: M::wrap,
        }
    }

    /// The sink into `queue` of the answers of the owner of `M`, as the outlet of a mechanism of
    /// the platform (PILLAR-18).
    pub fn outlet(queue: &UnboundedSender<Msg>) -> Arc<dyn Outlet<M>>
    where
        M: 'static,
    {
        Arc::new(Self::new(queue))
    }
}

/// A mechanism of the platform sends through the sink of the owner of its answers.
impl<M> Outlet<M> for Sink<M> {
    fn send(&self, answer: M) -> bool {
        Sink::send(self, answer)
    }

    fn is_closed(&self) -> bool {
        Sink::is_closed(self)
    }
}

impl<M> Sink<M> {
    /// The answer goes into the queue of the loop; false when the loop is gone and no one reads
    /// it.
    pub fn send(&self, answer: M) -> bool {
        self.queue.send((self.owner)(answer)).is_ok()
    }

    /// The loop is gone: a source that tells into this sink ends.
    pub fn is_closed(&self) -> bool {
        self.queue.is_closed()
    }

    /// The queue of the loop under this sink, for what is wrapped already: the answers of
    /// `perform`. One value carries both ways, so they reach the same queue in the order of the
    /// sends.
    pub(in crate::runtime) fn queue(&self) -> &UnboundedSender<Msg> {
        &self.queue
    }
}

/// A clone sends into the same queue, with the same wrap; the answer need not be `Clone`.
impl<M> Clone for Sink<M> {
    fn clone(&self) -> Self {
        Self {
            queue: self.queue.clone(),
            owner: self.owner,
        }
    }
}

#[cfg(test)]
#[path = "sink_tests.rs"]
mod tests;
