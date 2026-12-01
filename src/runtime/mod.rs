//! The runtime: what does the IO for the core (chapter 1 of the zendo book). It gives each event
//! to `update` as a message with its time, and does the commands that `update` returns.
pub mod clock;
mod driver;
mod driver_msgs;
mod driver_screen;
mod executor;
pub mod perform;
pub mod pointer;
mod perform_files;
pub mod services;
pub mod sources;

pub use driver::Driver;
pub use executor::Executor;

/// The facts of the machine that the core shows: the runtime reads them once, at the start.
pub fn machine() -> crate::core::app::Machine {
    crate::core::app::Machine { version: crate::setup::doctor::help_version(), dates: crate::text::editor::DateFormat::system() }
}
