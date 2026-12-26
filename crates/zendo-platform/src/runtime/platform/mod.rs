//! The platform of the runtime, which belongs to no pillar (ADR 0045, PILLAR-18), in four groups:
//! the event loop with its frames and its exit (`event_loop`), all that comes into the queue of
//! the loop (`inbound`), all that leaves the core (`outbound`), and the shared mechanisms of the
//! files (`files`). The handler of each pillar does its commands over it; the binding at the
//! runtime root gives it the app (PILLAR-12). Each module keeps its path by name.
pub mod event_loop;
pub mod files;
pub mod inbound;
pub mod outbound;
pub mod program;
#[cfg(test)]
mod test_program;
#[cfg(test)]
mod test_route;
#[cfg(test)]
mod test_sources;
#[cfg(any(test, feature = "testing"))]
pub mod testing;

pub use event_loop::{budget, clock, digest, exit, frames, tty};
pub(in crate::runtime) use files::folder_watch;
#[cfg(any(test, feature = "testing"))]
pub use files::tree_watch_hooks;
pub(crate) use files::tree_watcher;
pub use files::{syntax_load, tree_walk, tree_watch};
pub use inbound::{outlet, sources, writer};
pub use outbound::{EXIT_LIMIT, Executor};
pub use outbound::{abort, clipboard, executor, gate, route};
