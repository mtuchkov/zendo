//! The layer below the core (ADR 0049): the shared types of the core (`core::shared`), the text
//! (`text`) and the keys (`keys`). It does no IO and depends on no crate of zendo. Each module
//! keeps the path that it has in the root crate, so that the core and the root re-export it by
//! name and no path of a test changes. The helpers of the tests that build its types are the module
//! `testing`, which only the feature `testing` of a dev-dependency compiles.
pub mod core {
    pub mod shared;
}
pub mod keys;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod text;
