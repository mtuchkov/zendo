//! The terminal of zendo: the loop of the platform with the engine of the app, what the start of
//! the program hands over, and the tests of the loop with the app (PILLAR-12, ADR 0028). The loop
//! itself, the frame, the modes and the guard of the terminal live in the platform
//! (`platform::event_loop`).

#[path = "terminal_start.rs"]
mod start;

pub use crate::runtime::platform::event_loop::{
    Input, Restore, kitty, spawn_input, terminal_off, terminal_on,
};
pub use start::{Start, app_identity, machine, system_dates};
use start::{begin, started, tell_the_sync};

use crate::core::app::Msg;
use crate::runtime::Engine;
use crate::runtime::Executor;
use crate::runtime::platform::event_loop;
#[cfg(test)]
use crate::runtime::platform::testing;
use crate::runtime::platform::{frames, tty};
use crate::runtime::sink::Sink;
use anyhow::Result;
use ratatui::backend::Backend;
use std::io::Write;
use tokio::sync::mpsc;

/// The way the loop gets its executor: the one of the program, or one of a test.
pub(in crate::runtime) type Begin = fn(&Engine, &mut Start, mpsc::UnboundedSender<Msg>) -> Executor;

/// The loop of the program on the terminal `term`, which a writer of the frames takes over
/// (FRAME-1) through a terminal of its own (FAIL-8, S81-1): the terminal of ratatui writes
/// nothing more.
pub async fn run(
    term: ratatui::DefaultTerminal,
    app: &mut Engine,
    keys: &mut mpsc::UnboundedReceiver<Input>,
    start: &mut Start,
) -> Result<()> {
    drop(term);
    run_on(
        tty::writer_terminal(&Restore::given())?,
        app,
        keys,
        start,
        begin,
    )
    .await
}

/// The loop on the terminal `term`, whose other bytes go to `out`, which the writer holds as
/// `hold` says, with the executor of `begin`: what the notes sync wants the user to know comes to
/// the library, the executor runs the first commands, and the music and the tips start; `start`
/// gets what an exit gave up (S76-5).
pub(in crate::runtime) async fn run_on<B: Backend<Error: 'static> + Send + 'static>(
    terminal: (
        ratatui::Terminal<B>,
        impl Write + Send + 'static,
        frames::Hold,
    ),
    app: &mut Engine,
    keys: &mut mpsc::UnboundedReceiver<Input>,
    start: &mut Start,
    begin: Begin,
) -> Result<()> {
    let music = start.music;
    let mut given_up = start.given_up.take();
    let begun = |app: &Engine, results: mpsc::UnboundedSender<Msg>| {
        tell_the_sync(start, Sink::new(&results));
        (begin(app, start, results), started(music))
    };
    #[cfg(test)]
    testing::watch(&scenario::Watcher);
    let ran = event_loop::run_on(terminal, app, keys, begun, &mut given_up).await;
    start.given_up = given_up;
    ran
}

#[cfg(test)]
#[path = "terminal_tests.rs"]
pub(in crate::runtime) mod tests;

#[cfg(test)]
#[path = "terminal_scenario_tests.rs"]
pub(in crate::runtime) mod scenario;

#[cfg(test)]
#[path = "terminal_measure_tests.rs"]
mod measure;

#[cfg(test)]
#[path = "terminal_perf_tests.rs"]
mod perf;
