//! The runtime of zendo (ADR 0028, ADR 0049): all IO, the libraries of the agent, the language
//! servers, the sessions and the board, the documents on the disk, and setup without doctor. It
//! depends on the platform, the core and base among the crates of zendo. Each module keeps the path
//! that it has in the root crate, so that the root re-exports it by name and no path of a test
//! changes. The root reads the version and the build values and gives them at the start.
pub mod agent;
pub mod board;
pub mod docs;
pub mod lsp;
pub mod mcp;
pub mod procs;
pub mod repo;
pub mod runtime;
pub mod session;
pub mod setup;
pub mod telemetry;

#[cfg(test)]
use zendo_base::testing;
use zendo_base::{keys, text};
use zendo_core::core;
/// The writes of user data (FAIL-2), which the platform holds (ADR 0049).
pub use zendo_platform::atomic;
