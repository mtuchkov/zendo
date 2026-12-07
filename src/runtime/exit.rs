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

/// What the whole exit did.
#[derive(Debug, PartialEq, Eq)]
pub enum Exit {
    Stays,
    /// The program ends; the message of what the exit gave up, for the terminal after it.
    Ends(Option<String>),
}

/// The exit in its order (WRITE-7): the writes of documents end first, within `limit`, while the
/// screen draws; a write that fails keeps zendo open before the steps of the quit stop anything
/// (S76-6); then `settle`, the steps of the quit, which can keep zendo open too; then the commands
/// in order get the rest of the one limit (S76-2). `step` gives a message to the core and does its
/// commands.
pub async fn exit(app: &mut App, executor: &mut Executor, results: &mut UnboundedReceiver<Msg>, limit: Duration, (mut step, mut settle): (impl FnMut(&mut App, &Executor, Msg), impl FnMut(&mut App, &Executor) -> bool), mut draw: impl FnMut(&mut App, &Executor)) -> Exit {
    let started = std::time::Instant::now();
    let shared: &Executor = executor;
    let left = leave(app, results, limit, |app: &mut App, msg: Msg| step(app, shared, msg), |app: &mut App| draw(app, shared)).await;
    if left == Left::Stays || !settle(app, executor) {
        return Exit::Stays;
    }
    Exit::Ends(end(app, executor, limit.saturating_sub(started.elapsed()), draw))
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
/// given up. The message names the documents whose writes did not end, for the screen and for the
/// terminal after the exit (FAIL-6, S76-5).
pub fn end(app: &mut App, executor: &mut Executor, limit: Duration, mut draw: impl FnMut(&mut App, &Executor)) -> Option<String> {
    let change = executor.finish(limit)?;
    let mut names: Vec<String> = app.docs.writes().waiting_paths().iter().map(|p| p.display().to_string()).collect();
    names.sort();
    let what = if names.is_empty() { change.to_string() } else { format!("the write of {}", names.join(", ")) };
    let why = format!("zendo ended before {what} ended: a file written in place keeps its backup name~~ for the next start");
    // The commands of this step have no executor to go to: it ends.
    let ((), _late) = crate::core::app::step::run(app, |app, _| crate::core::app::info::flash(app, why.clone()));
    draw(app, executor);
    executor.give_up();
    Some(why)
}

#[cfg(test)]
#[path = "exit_tests.rs"]
mod tests;
