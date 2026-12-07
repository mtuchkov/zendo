//! The exit (WRITE-7): the loop takes the answers of the writes of documents and draws while it
//! waits, until none waits or the time limit ends. A write that fails at the exit keeps zendo
//! open with its text not saved, once (WRITE-3, FAIL-1). At the end the executor gets the rest of
//! the limit; a write that does not end in it is given up: a write in place that stops keeps the
//! backup of the file, which the next start reconciles (FAIL-7, WRITE-23).
use std::time::Duration;

use tokio::sync::mpsc::UnboundedReceiver;

use super::Executor;
use crate::core::app::{App, Msg};

/// What the exit did.
#[derive(Debug, PartialEq, Eq)]
pub enum Left {
    /// No write waits, or the time limit ended: the program ends.
    Ends,
    /// A write failed during the exit: zendo stays open.
    Stays,
}

/// Waits for the writes of the exit, with the limit `limit`: `step` gives a message to the core
/// and does its commands, `draw` draws the screen, which shows "saving…".
pub async fn leave(app: &mut App, results: &mut UnboundedReceiver<Msg>, limit: Duration, mut step: impl FnMut(&mut App, Msg), mut draw: impl FnMut(&mut App)) -> Left {
    let end = tokio::time::Instant::now() + limit;
    draw(app);
    while !crate::core::app::cli::writes_done(app) {
        match tokio::time::timeout_at(end, results.recv()).await {
            Ok(Some(msg)) => step(app, msg),
            _ => break,
        }
        if !app.quit {
            draw(app);
            return Left::Stays;
        }
        draw(app);
    }
    Left::Ends
}

/// The end of the executor, with the limit `limit`: a command in order that still runs then is
/// named on the screen and given up.
pub fn end(app: &mut App, executor: &mut Executor, limit: Duration, mut draw: impl FnMut(&mut App, &Executor)) {
    let Some(change) = executor.finish(limit) else { return };
    // The commands of this step have no executor to go to: it ends.
    let ((), _late) = crate::core::app::step::run(app, |app, _| crate::core::app::info::flash(app, format!("zendo ends before {change} ended")));
    draw(app, executor);
    executor.give_up();
}

#[cfg(test)]
#[path = "exit_tests.rs"]
mod tests;
