//! The runtime: what does the IO for the core (chapter 1 of the zendo book). It gives each event
//! to `update` as a message with its time, and does the commands that `update` returns.
pub mod clock;
mod driver;
mod executor;
pub mod perform;
pub mod services;
pub mod sources;

pub use driver::Driver;
pub use executor::Executor;
