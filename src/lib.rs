//! The root of zendo (ADR 0049): the program, the mocks, doctor and the build values. It re-exports
//! the modules of base, the core and the runtime by name, at the paths that they had in this
//! crate, so that no path of the program or of `tests/` changes.
pub use zendo_base::{keys, text};
pub use zendo_core::{core, responsiveness};
pub use zendo_runtime::{
    agent, atomic, board, docs, lsp, mcp, procs, repo, runtime, session, telemetry,
};

/// Setup and state: the modules of the runtime, and `zendo setup` and `zendo doctor`, which are of
/// the root (ADR 0049).
pub mod setup {
    pub mod doctor;
    pub use zendo_runtime::setup::{answers, codex_trust, config, exe, fonts, logs, state, sync};
}
