//! All that leaves the core: the executor of the commands, the lane of the commands in order, the
//! aborts of the tasks by ticket (TICKET-8), the gate, the route of the program and the clipboard
//! of the system.
pub mod abort;
pub mod clipboard;
pub mod executor;
pub mod gate;
pub(in crate::runtime) mod lane;
pub mod route;

pub use executor::{EXIT_LIMIT, Executor};

#[cfg(test)]
use super::test_route;
use super::{budget, digest, sources, writer};
