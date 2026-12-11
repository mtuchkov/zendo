//! The runtime: what does the IO for the core (chapter 1 of the zendo book). It gives each event
//! to `update` as a message with its time, and does the commands that `update` returns.
pub mod clock;
pub mod budget;
pub mod block_sum;
pub mod digest;
mod abort;
mod agent_gate;
mod driver;
mod driver_msgs;
mod driver_screen;
mod executor;
pub mod exit;
mod guard;
mod lane;
mod folder_watch;
mod syntax_watch;
pub mod frames;
pub mod large_save;
mod write_locked;
pub mod line_scan;
pub mod perform;
pub mod range_scan;
pub mod range_read;
pub mod pointer;
mod perform_files;
mod perform_forks;
mod perform_backup;
pub mod services;
pub mod sources;
pub(crate) mod tree_watch;
mod tree_watching;
pub(crate) mod tree_watcher;
pub mod terminal;
/// The folders of the tests: a test helper of the crate, not of the runtime; the integration
/// tests name it here.
pub use crate::test_folder;
pub mod tty;
mod writer;

pub use driver::Driver;
pub use executor::{EXIT_LIMIT, Executor};

/// A new identity of an app of this process, for `app::new::init`: no two apps get the same one.
/// The cache of the view is shared by the apps of a thread, and keeps the results of each apart
/// by it (VIEW-6).
pub fn app_identity() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// The facts of the machine that the core shows: the runtime reads them once, at the start. The
/// program adds the fonts, the message board, whether the actions are measured and the folder of
/// the locks of the user (`main`); the test driver sets the folder of the locks of its context
/// (`Driver::on_machine`), so each start reads the keymap under a lock (WRITE-17, A3R-100,
/// A3R-110, A3R-120).
pub fn machine() -> crate::core::app::Machine {
    crate::core::app::Machine { version: crate::setup::doctor::help_version(), dates: crate::text::editor::DateFormat::system(), ..Default::default() }
}

/// The stamp of the plugin folder of the syntaxes: a test sees a new syntax come (SYNTAX-5).
#[cfg(test)]
pub(crate) fn syntax_stamp(dir: &std::path::Path) -> Vec<(std::path::PathBuf, u64, Option<std::time::SystemTime>)> {
    syntax_watch::stamp(dir)
}
