pub mod agent;
pub mod atomic;
pub mod core;
pub mod board;
pub mod docs;
pub mod keys;
pub mod mcp;
pub mod procs;
pub mod repo;
pub mod responsiveness;
pub mod runtime;
pub mod music;
pub mod session;
pub mod setup;
pub mod tea_demo;
pub mod telemetry;
pub mod text;
pub mod tui;

// The paths of the core before its move into `src/core` (stage 5 of the move to the core and the
// runtime); they go when the code and the tests name `core`.
pub use self::core::{app, ui};
