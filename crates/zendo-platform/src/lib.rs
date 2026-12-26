//! The platform of zendo (ADR 0049, PILLAR-18): the event loop, the executor, the services of IO
//! and the file mechanisms, below the pillars of the runtime, and the writes of user data
//! (`atomic`, FAIL-2). It depends on base only among the crates of zendo, so it names neither the
//! core nor a pillar: the binding at the runtime root gives it the app. Each module keeps the path
//! that it has in the root crate (`runtime::platform`, `atomic`), so that the runtime and the root
//! re-export it by name and no path of a test changes.
pub mod runtime {
    pub mod platform;
}
pub mod atomic;

use zendo_base::{core, keys, text};
