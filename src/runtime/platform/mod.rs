//! The platform of the runtime, which belongs to no pillar (ADR 0045): the engine, the terminal,
//! the test driver and the file layer. The handler of each pillar does its commands over it.
pub(super) mod abort;
pub mod block_sum;
pub mod budget;
pub(crate) mod clipboard;
pub mod clock;
pub mod digest;
pub mod disk_look;
pub(super) mod driver;
pub(super) mod driver_msgs;
pub(super) mod driver_screen;
pub(super) mod executor;
pub mod exit;
pub(super) mod exit_words;
pub(super) mod folder_watch;
pub mod frames;
pub(super) mod given_paths;
pub(super) mod lane;
pub mod line_scan;
pub mod perform;
pub(super) mod placed;
pub mod services;
pub mod sink;
pub mod sources;
pub(super) mod sources_polled;
pub mod syntax_load;
pub mod terminal;
pub mod tree_git;
pub(super) mod tree_git_submodule;
#[cfg(test)]
mod tree_tests;
pub(crate) mod tree_walk;
pub(crate) mod tree_watch;
#[cfg(test)]
pub(super) mod tree_watch_hooks;
pub(crate) mod tree_watcher;
pub(super) mod tree_watching;
pub(super) mod write_locked;
use crate::core::app;
use crate::text::editor::DateFormat;
use std::env;
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(test)]
pub(crate) mod test_app;
pub mod tty;
pub(super) mod writer;

pub use driver::Driver;
pub use executor::{EXIT_LIMIT, Executor};

/// A new identity of an app of this process, for `app::new::init`: no two apps get the same one.
/// The cache of the view is shared by the apps of a thread, and keeps the results of each apart
/// by it (VIEW-6).
pub fn app_identity() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The facts of the machine that the core shows: the runtime reads them once, at the start. The
/// program adds the version of the help, which `setup::doctor` above the runtime makes, the fonts,
/// the message board and whether the actions are measured (`main`); with no version, the help
/// shows none. The keymap file is no fact of the machine:
/// `config::settings_of` reads it under the locks of the program, and `Driver::on_machine` under
/// those of its context (WRITE-17, A3R-100, A3R-110, A3R-120).
pub fn machine() -> app::Machine {
    app::Machine {
        dates: system_dates(),
        ..Default::default()
    }
}

/// The format of the dates of the locale of the system: the first of `LC_ALL`, `LC_TIME` and
/// `LANG` that is set and not empty (TEXT-15). The runtime reads the environment; `text` only
/// turns the name of the locale into a format (CORE-1).
pub fn system_dates() -> DateFormat {
    let var = ["LC_ALL", "LC_TIME", "LANG"]
        .into_iter()
        .filter_map(|v| env::var(v).ok())
        .find(|v| !v.is_empty());
    DateFormat::from_locale(&var.unwrap_or_default())
}
