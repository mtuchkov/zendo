//! The runtime: what does the IO for the core (chapter 1 of the zendo book). It gives each event
//! to `update` as a message with its time, and does the commands that `update` returns. Each
//! pillar has its handler in a folder of its own, over the platform, which belongs to no pillar
//! (ADR 0045). The modules beside this file assemble the app over the pillars and the platform:
//! the router of the commands (`perform`), the services, the sinks of the owners of the answers,
//! the starter of the subscriptions, the engine that the loop runs and the test driver
//! (PILLAR-12).
mod agent;
pub mod codenav;
pub mod docs;
mod driver;
mod driver_msgs;
mod driver_screen;
pub mod engine;
#[cfg(test)]
mod executor_hooks;
mod exit_words;
mod machine;
pub mod media;
pub mod perform;
/// The platform below the pillars (ADR 0049, PILLAR-18), from its crate.
pub use zendo_platform::runtime::platform;
mod route;
pub mod screen;
mod services;
pub mod sink;
pub mod starter;
pub mod terminal;
#[cfg(test)]
pub(crate) mod test_app;

pub use driver::Driver;
pub use engine::Engine;
pub use route::{Executor, Router};
