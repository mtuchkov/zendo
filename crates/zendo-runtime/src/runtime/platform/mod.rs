//! The platform of the runtime, which belongs to no pillar (ADR 0045): the event loop, the executor
//! and the file layer. The handler of each pillar does its commands over it; the binding at the
//! runtime root gives it the app (PILLAR-12).
pub(super) mod abort;
pub mod block_sum;
pub mod budget;
pub(crate) mod clipboard;
pub mod clock;
pub mod digest;
pub mod disk_look;
pub mod event_loop;
pub(super) mod executor;
pub mod exit;
pub(super) mod folder_watch;
pub mod frames;
pub(super) mod gate;
pub(super) mod given_paths;
pub(super) mod lane;
pub mod line_scan;
pub mod outlet;
pub(super) mod placed;
pub mod program;
pub mod sources;
pub mod syntax_load;
#[cfg(test)]
pub(crate) mod test_app;
pub mod tree_git;
pub(super) mod tree_git_submodule;
#[cfg(test)]
mod tree_tests;
pub(crate) mod tree_walk;
pub(crate) mod tree_watch;
#[cfg(test)]
pub(super) mod tree_watch_hooks;
pub(crate) mod tree_watcher;
pub(super) mod tree_watching;
pub mod tty;
pub(super) mod write_locked;
pub(super) mod writer;

pub use executor::{EXIT_LIMIT, Executor};
