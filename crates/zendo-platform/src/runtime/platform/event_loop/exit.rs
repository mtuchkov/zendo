//! The exit (WRITE-7): the loop takes the answers of the writes of documents and draws while it
//! waits, until none waits or the time limit ends. A write that fails at the exit keeps zendo
//! open with its text not saved, once (WRITE-3, FAIL-1). At the end the executor gets the rest of
//! the limit; a write that does not end in it is given up: a write in place that stops keeps the
//! backup of the file, which the next start reconciles (FAIL-7, WRITE-23).
use std::time::Duration;

use tokio::sync::mpsc::UnboundedReceiver;

use super::Executor;
use super::program::{CmdOf, MsgOf, Program, Told};
use super::route::Route;
use crate::runtime::platform::clock;
use std::path::PathBuf;
use std::{iter, time as std_time};
use tokio::time as tokio_time;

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

/// The exit in its order (WRITE-7): the writes of documents end first, before `deadline`, which
/// the loop keeps across the calls of one quit (S76-2), while the
/// screen draws; a write that fails keeps zendo open before the steps of the quit stop anything
/// (S76-6); then `settle`, the steps of the quit, which can keep zendo open too; then the commands
/// in order get the rest of the one limit (S76-2). `step` gives a message to the core and does its
/// commands.
pub async fn exit<P: Program>(
    app: &mut P,
    executor: &mut Executor<P::Route>,
    results: &mut UnboundedReceiver<MsgOf<P>>,
    deadline: std_time::Instant,
    (mut step, mut settle): (
        impl FnMut(&mut P, &Executor<P::Route>, MsgOf<P>),
        impl FnMut(&mut P, &Executor<P::Route>) -> bool,
    ),
    mut draw: impl FnMut(&mut P, &Executor<P::Route>),
) -> Exit {
    let limit = deadline.saturating_duration_since(std_time::Instant::now());
    let started = std_time::Instant::now();
    let shared: &Executor<P::Route> = executor;
    let left = leave(
        app,
        results,
        limit,
        |app: &mut P, msg: MsgOf<P>| step(app, shared, msg),
        |app: &mut P| draw(app, shared),
    )
    .await;
    if left == Left::Stays || !settle(app, executor) {
        return Exit::Stays;
    }
    Exit::Ends(end(
        app,
        executor,
        limit.saturating_sub(started.elapsed()),
        draw,
    ))
}

/// The exit as the loop calls it after each step (WRITE-7): none while no quit is asked. The
/// deadline of the first call of a quit holds across the calls of the loop while the quit stays
/// asked; a call with no quit clears it, so the next quit has a limit of its own (S76-2).
pub async fn leaving<P: Program>(
    app: &mut P,
    executor: &mut Executor<P::Route>,
    results: &mut UnboundedReceiver<MsgOf<P>>,
    (deadline, limit): (&mut Option<std_time::Instant>, Duration),
    steps: (
        impl FnMut(&mut P, &Executor<P::Route>, MsgOf<P>),
        impl FnMut(&mut P, &Executor<P::Route>) -> bool,
    ),
    draw: impl FnMut(&mut P, &Executor<P::Route>),
) -> Option<Exit> {
    if !app.quit() {
        *deadline = None;
        return None;
    }
    let until = *deadline.get_or_insert_with(|| std_time::Instant::now() + limit);
    Some(exit(app, executor, results, until, steps, draw).await)
}

/// Waits for the writes of the exit, with the limit `limit`: `step` gives a message to the core
/// and does its commands, `draw` draws the screen, which shows "saving…".
pub async fn leave<P: Program>(
    app: &mut P,
    results: &mut UnboundedReceiver<MsgOf<P>>,
    limit: Duration,
    mut step: impl FnMut(&mut P, MsgOf<P>),
    mut draw: impl FnMut(&mut P),
) -> Left {
    let end = tokio_time::Instant::now() + limit;
    draw(app);
    while !app.writes_done() {
        match tokio_time::timeout_at(end, results.recv()).await {
            Ok(Some(msg)) => step(app, msg),
            _ => break,
        }
        if !app.quit() {
            draw(app);
            return Left::Stays;
        }
        draw(app);
    }
    Left::Ends
}

/// The end of the executor, with the limit `limit`: a command in order that still runs then is
/// given up. The message names the documents whose writes did not end and the moves that had no
/// answer, for the screen and for the terminal after the exit (FAIL-6, S76-5, S76-38).
pub fn end<P: Program>(
    app: &mut P,
    executor: &mut Executor<P::Route>,
    limit: Duration,
    draw: impl FnMut(&mut P, &Executor<P::Route>),
) -> Option<String> {
    let change = executor.finish(limit);
    ended(app, executor, change, draw)
}

/// The end after the executor finished with `change` that did not end: the message of what the
/// exit gave up, also on the screen.
fn ended<P: Program>(
    app: &mut P,
    executor: &mut Executor<P::Route>,
    change: Option<&'static str>,
    draw: impl FnMut(&mut P, &Executor<P::Route>),
) -> Option<String> {
    let moves = app.moves(change);
    // The writes that the lane held behind a command that did not end never ran (B4B-173).
    let unsent = executor.writes_not_sent();
    told(app, executor, app.given_up(change, moves, &unsent), draw)
}

/// The message `why` of what the exit gave up, also on the screen; the executor gives up what
/// still runs.
fn told<P: Program>(
    app: &mut P,
    executor: &mut Executor<P::Route>,
    why: Option<String>,
    mut draw: impl FnMut(&mut P, &Executor<P::Route>),
) -> Option<String> {
    let why = why?;
    // The words go to the status bar as a message, in a full step of the core: with a quit asked
    // earlier the step asks for what follows the state too, and these commands have no executor
    // to go to: it ends.
    let said = app.message(Told::Say(why.clone()));
    let _late = app.update(said, clock::now());
    // The telemetry ended in `finish`: this draw has no measurement by design. On the quit the
    // writer of the frames ended before, so the draw stops before its view (S81-19).
    draw(app, executor);
    executor.give_up();
    Some(why)
}

/// A way out of the loop with no exit, as an error of the draw: the text that waits for its
/// autosave and the text of a failed write go to the writer, as at a quit (B4B-2), unless the quit
/// asked for its writes already (B4B-21); the executor ends within the time limit, and the model
/// takes the answers of the writes from `results`, so that `given_up` gets only what the exit gave
/// up, with the moves that waited and the texts whose write failed, and the last sync of the notes
/// waits for the next start only then (WRITE-7, FAIL-2, S76-10, B4B-20, B4B-40, B4B-41). A result with no error changes nothing. A panic does no step of the model, which the
/// panic can have left half changed: the executor does the writes that were asked before it.
pub fn way_out<T, E, P: Program>(
    result: Result<T, E>,
    app: &mut P,
    executor: &mut Executor<P::Route>,
    results: &mut UnboundedReceiver<MsgOf<P>>,
    given_up: &mut Option<String>,
) -> Result<T, E> {
    way_out_limited(super::EXIT_LIMIT, result, app, executor, results, given_up)
}

/// As `way_out`, with the time limit `limit` of the exit in place of `EXIT_LIMIT`: a test whose
/// subject is not the limit gives one far above the time of its writes, so that a slow disk of a
/// loaded machine does not run out of it (AGENTS.md, Tests). A hook of the tests, behind the
/// feature `testing`.
#[cfg(any(test, feature = "testing"))]
pub fn way_out_within<T, E, P: Program>(
    limit: Duration,
    result: Result<T, E>,
    app: &mut P,
    executor: &mut Executor<P::Route>,
    results: &mut UnboundedReceiver<MsgOf<P>>,
    given_up: &mut Option<String>,
) -> Result<T, E> {
    way_out_limited(limit, result, app, executor, results, given_up)
}

/// `way_out` with the time limit `limit` of the exit.
fn way_out_limited<T, E, P: Program>(
    limit: Duration,
    result: Result<T, E>,
    app: &mut P,
    executor: &mut Executor<P::Route>,
    results: &mut UnboundedReceiver<MsgOf<P>>,
    given_up: &mut Option<String>,
) -> Result<T, E> {
    if result.is_err() {
        // The core quits unless the quit asked for its writes already (B4B-21). The message is a
        // full step of the core: also with a quit asked earlier, its commands are those of a step,
        // the asks that follow the state, which go to the executor before it ends.
        let way_out = app.message(Told::WayOut);
        let saves = app.update(way_out, clock::now());
        saves.into_iter().for_each(|command| executor.run(command));
        let end = std_time::Instant::now() + limit;
        let change = executor.finish(limit);
        // The moves that wait now: the answer of a move can release a held move, whose command no
        // executor takes any more, so the moves are read before the model takes the answers
        // (B4B-41). Each answer goes to the model, also of a new note on its free name and of a
        // backup that stops a write (B4B-60). The held moves before the answers; after the
        // answers, the sent moves that still wait, when a command did not end (B4B-80).
        let held = app.moves(None);
        let late = drained(app, results);
        // A save that an answer released goes to the writer now, within the one limit (B4B-120).
        let mut unsent = late_writes(app, executor, results, late, end);
        // The writes that the lane held behind a command that did not end never ran (B4B-173).
        unsent.extend(executor.writes_not_sent());
        // A held move that went back with a refusal waits no more: the words after the exit name
        // the refusal (B4B-95).
        let waiting = app.moves(Some("a command"));
        let mut moves: Vec<String> = held
            .into_iter()
            .filter(|move_| waiting.contains(move_))
            .collect();
        moves.extend(
            app.moves(change)
                .into_iter()
                .filter(|still| !moves.contains(still))
                .collect::<Vec<_>>(),
        );
        let why = app.way_out_words(change, moves, &unsent);
        *given_up = told(app, executor, why, |_, _| {});
    }
    result
}

/// The answers that wait go to the model; the commands of their steps.
fn drained<P: Program>(app: &mut P, results: &mut UnboundedReceiver<MsgOf<P>>) -> Vec<CmdOf<P>> {
    iter::from_fn(|| results.try_recv().ok())
        .flat_map(|msg| app.update(msg, clock::now()))
        .collect()
}

/// The commands of the files among `late`, the commands of the steps of the answers after the end
/// of the executor: a move that the answer of the move before it released, and a save that the
/// answer of its move released (B4B-120, B4B-141). The executor does them in their order until
/// `end`, and their answers go to the model, round after round, so that a chain of moves ends
/// when there is time; the other commands have no executor to go to. The paths of the writes
/// that did not go.
fn late_writes<P: Program>(
    app: &mut P,
    executor: &Executor<P::Route>,
    results: &mut UnboundedReceiver<MsgOf<P>>,
    mut late: Vec<CmdOf<P>>,
    end: std_time::Instant,
) -> Vec<PathBuf> {
    // A write of a document, a move and a note that follows are what the router names.
    let of_files = |cmd: &CmdOf<P>| <P::Route as Route>::of_files(cmd);
    // Each round does what the answers of the round before released; a chain has a round for each
    // of its moves and one for the saves.
    for _ in 0..16 {
        let now: Vec<CmdOf<P>> = late.into_iter().filter(of_files).collect();
        if now.is_empty() {
            return Vec::new();
        }
        let left = executor.do_late(now, end);
        if !left.is_empty() {
            // The answers of what the round did go to the model before the moves are named
            // (B4B-151); what they release has no time left.
            late = left;
            late.extend(drained(app, results));
            break;
        }
        late = drained(app, results);
    }
    late.iter()
        .filter_map(|cmd| <P::Route as Route>::write_of(cmd).cloned())
        .collect()
}

/// What the terminal shows after an exit that gave up `why`: the notes sync waits for the next
/// start only when a notes repo is set (S76-5).
pub fn last_words(why: &str, notes: bool) -> String {
    let sync = if notes {
        "; the notes sync at the next start"
    } else {
        ""
    };
    format!("zendo: {why}{sync}")
}

#[cfg(test)]
#[path = "exit_tests.rs"]
mod tests;
