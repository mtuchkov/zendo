//! The runtime: what does the IO for the core (chapter 1 of the zendo book). It gives each event
//! to `update` as a message with its time, and does the commands that `update` returns.
mod abort;
mod agent_gate;
pub mod block_sum;
mod board_worker;
pub mod budget;
pub mod clock;
mod copy_worker;
pub mod digest;
pub mod disk_look;
mod driver;
mod driver_msgs;
mod driver_screen;
mod executor;
pub mod exit;
mod exit_words;
pub(crate) mod find;
mod folder_watch;
pub mod frames;
mod given_paths;
mod lane;
pub mod large_save;
pub mod line_scan;
mod link_resolve;
pub mod lsp_client;
pub mod lsp_servers;
pub mod music;
pub mod perform;
mod perform_backup;
mod perform_board;
mod perform_docs;
mod perform_files;
mod perform_fonts;
mod perform_forks;
mod perform_link;
mod perform_music;
mod perform_settings;
mod perform_view;
mod placed;
pub mod pointer;
pub mod range_read;
pub mod range_scan;
pub mod services;
pub mod sink;
pub mod sources;
mod sources_polled;
pub mod syntax_load;
mod syntax_watch;
mod tab_whose;
pub mod terminal;
pub mod tree_git;
pub mod tree_git_base;
pub mod tree_git_read;
mod tree_git_submodule;
#[cfg(test)]
mod tree_tests;
pub(crate) mod tree_walk;
pub(crate) mod tree_watch;
#[cfg(test)]
mod tree_watch_hooks;
pub(crate) mod tree_watcher;
mod tree_watching;
mod uncovered;
mod write_locked;
use crate::core::app;
use crate::setup::doctor;
/// The folders of the tests: a test helper of the crate, not of the runtime; the integration
/// tests name it here.
pub use crate::test_folder;
use crate::text::editor::DateFormat;
use std::env;
use std::sync::atomic::{AtomicU64, Ordering};
pub mod tty;
mod writer;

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
/// program adds the fonts, the message board and whether the actions are measured (`main`). The
/// keymap file is no fact of the machine: `config::settings_of` reads it under the locks of the
/// program, and `Driver::on_machine` under those of its context (WRITE-17, A3R-100, A3R-110,
/// A3R-120).
pub fn machine() -> app::Machine {
    app::Machine {
        version: doctor::help_version(),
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
