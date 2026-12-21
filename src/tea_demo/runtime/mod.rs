//! The runtime of the tea demo only does (chapter 1 of the zendo book): it reads the terminal,
//! runs the commands of the core, watches the state file and writes the frames.

mod budget;
mod disk;
mod executor;
mod frames;
mod hit_map;
mod input;
mod keys;
mod run_loop;
mod safe_file;
mod saver;
mod sources;
mod telemetry;
#[cfg(test)]
mod test_folder;
mod watch;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use std::{env, fs, io, panic, process};

use anyhow::Context;
use ratatui::crossterm::event::{DisableMouseCapture, EnableMouseCapture, KeyEvent};
use ratatui::crossterm::execute;
use ratatui::layout::{Position, Size};

use crate::tea_demo::core::{self, Config, Msg};
use frames::Writer;
use run_loop::{Services, run_loop};
use safe_file::SafeFile;
use telemetry::Telemetry;
use tokio::sync::mpsc;
use watch::FolderWatch;

const SEED_DELAY: Duration = Duration::from_millis(400);

/// What wakes the loop.
pub enum Event {
    Input(Input),
    Msg(Msg),
    /// The end of a write of the saved state, with its result.
    Saved(Msg),
}

/// The terminal input, before the hit map turns a click into a message.
pub enum Input {
    Key(KeyEvent),
    Click(Position),
    Resize(Size),
}

pub async fn run() -> anyhow::Result<()> {
    let folder = folder().context("no home folder for the state of the demo")?;
    // Before the first frame, as the read of a config (CORE-6): the folder of the state file.
    fs::create_dir_all(&folder).with_context(|| format!("cannot create {}", folder.display()))?;
    let file = folder.join("state.toml");
    let telemetry = Telemetry::open(folder.join("telemetry.jsonl"));

    let terminal = ratatui::init();
    let restore = Restore::arm();
    execute!(io::stdout(), EnableMouseCapture)?;
    // A seam for the test of FAIL-8: a panic while the demo holds the terminal.
    assert!(
        env::var_os("ZENDO_TEA_DEMO_PANIC").is_none(),
        "a panic for the test of the terminal"
    );
    let size = terminal.size()?;
    let (sender, mut events) = mpsc::unbounded_channel();
    input::spawn(sender.clone());
    let mut screen = Writer::spawn(terminal, telemetry.clone());
    let disk = SafeFile::new(file.clone());
    // The core shows the name of the backup, and only the disk knows it.
    let backup = disk
        .backup()
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let services = Services {
        disk: Arc::new(disk),
        seed_delay: SEED_DELAY,
        telemetry,
        watch: Some(Arc::new(FolderWatch::new(file))),
    };

    let (model, cmds) = core::init(Config {
        size,
        keymap: keys::keymap(),
        backup,
    });
    run_loop(model, cmds, &mut events, sender, services, &mut screen).await;
    // The last frame reaches the terminal before the terminal goes back to the shell.
    screen.finish();
    drop(restore);
    // The exit waited for the writes up to its limit (WRITE-7). A write that still runs keeps its
    // backup (FAIL-7); the end of the asynchronous runtime would wait for it without a limit.
    process::exit(0)
}

/// Gives the terminal back to the shell on each way out of `run`: the end, an early error, and
/// a panic.
struct Restore;

impl Restore {
    /// The panic hook of ratatui leaves raw mode and the alternate screen; this one lets the
    /// mouse go first. The hook from before, which the program set first, then ends the program;
    /// in the demo its time limit starts only after these writes to the terminal.
    fn arm() -> Self {
        let leave = panic::take_hook();
        panic::set_hook(Box::new(move |panic| {
            let _ = execute!(io::stdout(), DisableMouseCapture);
            leave(panic);
        }));
        Self
    }
}

impl Drop for Restore {
    fn drop(&mut self) {
        // A terminal that fails here is gone; the exit comes all the same.
        let _ = execute!(io::stdout(), DisableMouseCapture);
        ratatui::restore();
    }
}

/// `$XDG_DATA_HOME/zendo/tea-demo`, by default `~/.local/share/zendo/tea-demo`.
fn folder() -> Option<PathBuf> {
    let var = |name| {
        env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let data =
        var("XDG_DATA_HOME").or_else(|| var("HOME").map(|home| home.join(".local/share")))?;
    Some(data.join("zendo/tea-demo"))
}
