//! The core of the TUI (ADR 0028, ADR 0049): the model, `update`, the view and the jobs of the
//! agent (`core`), and the measure of its responsiveness (`responsiveness`). It does no IO and
//! depends only on base among the crates of zendo. Each module keeps the path that it has in the
//! root crate, so that the runtime and the root re-export it by name and no path of a test changes.
//! The test hooks of the core for the unit tests of the crates above it are in
//! `core::app::testing`, which only the feature `testing` of a dev-dependency compiles.
// ADR 0049 (The standard library): no call that clippy.toml bans and no standard stream, also
// through a macro; clippy.toml lets a test print. A forbid, not a deny: no `allow` or `expect`
// turns a ban off (E0453). No unsafe code either: a pointer cast would reach a pillar that the
// root keeps (`app::shown::Kept`) past its parent (D-R1-2).
#![forbid(
    unsafe_code,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::dbg_macro
)]
pub mod core;
pub mod responsiveness;

#[cfg(test)]
use zendo_base::testing;
use zendo_base::{keys, text};
