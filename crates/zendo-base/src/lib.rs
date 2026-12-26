//! The layer below the core (ADR 0049): the shared types of the core (`core::shared`), the text
//! (`text`) and the keys (`keys`). It does no IO and depends on no crate of zendo. Each module
//! keeps the path that it has in the root crate, so that the core and the root re-export it by
//! name and no path of a test changes. The helpers of the tests that build its types are the module
//! `testing`, which only the feature `testing` of a dev-dependency compiles.
// ADR 0049 (The standard library): no call that clippy.toml bans and no standard stream, also
// through a macro; clippy.toml lets a test print. A forbid, not a deny: no `allow` or `expect`
// turns a ban off (E0453).
#![forbid(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::dbg_macro
)]
pub mod core {
    pub mod shared;
}
pub mod keys;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod text;
