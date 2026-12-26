//! The platform of the runtime, which belongs to no pillar (ADR 0045): the event loop, the executor
//! and the file layer. The handler of each pillar does its commands over it; the binding at the
//! runtime root gives it the app (PILLAR-12).
pub(super) mod abort;
pub mod budget;
pub(crate) mod clipboard;
pub mod clock;
pub mod digest;
pub mod event_loop;
pub(super) mod executor;
pub mod exit;
pub(super) mod folder_watch;
pub mod frames;
pub mod gate;
pub(super) mod given_paths;
pub(super) mod lane;
pub mod outlet;
pub mod program;
pub mod route;
pub mod sources;
pub mod syntax_load;
#[cfg(test)]
mod test_program;
#[cfg(test)]
mod test_route;
#[cfg(test)]
mod test_sources;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub(crate) mod tree_walk;
pub(crate) mod tree_watch;
#[cfg(test)]
pub(super) mod tree_watch_hooks;
pub(crate) mod tree_watcher;
pub(super) mod tree_watching;
pub mod tty;
pub(super) mod writer;

pub use executor::{EXIT_LIMIT, Executor};
