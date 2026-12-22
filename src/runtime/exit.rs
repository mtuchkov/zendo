//! The exit (WRITE-7): the loop takes the answers of the writes of documents and draws while it
//! waits, until none waits or the time limit ends. A write that fails at the exit keeps zendo
//! open with its text not saved, once (WRITE-3, FAIL-1). At the end the executor gets the rest of
//! the limit; a write that does not end in it is given up: a write in place that stops keeps the
//! backup of the file, which the next start reconciles (FAIL-7, WRITE-23).
use std::time::Duration;

use tokio::sync::mpsc::UnboundedReceiver;

use super::Executor;
use crate::core::app::{App, Msg, cli, query, step};
use crate::core::{app, docs, leaving, status};
use crate::runtime::{clock, writer};
use std::{iter, time as std_time};
use std::path::PathBuf;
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
pub async fn exit(app: &mut App, executor: &mut Executor, results: &mut UnboundedReceiver<Msg>, deadline: std_time::Instant, (mut step, mut settle): (impl FnMut(&mut App, &Executor, Msg), impl FnMut(&mut App, &Executor) -> bool), mut draw: impl FnMut(&mut App, &Executor)) -> Exit {
    let limit = deadline.saturating_duration_since(std_time::Instant::now());
    let started = std_time::Instant::now();
    let shared: &Executor = executor;
    let left = leave(app, results, limit, |app: &mut App, msg: Msg| step(app, shared, msg), |app: &mut App| draw(app, shared)).await;
    if left == Left::Stays || !settle(app, executor) {
        return Exit::Stays;
    }
    Exit::Ends(end(app, executor, limit.saturating_sub(started.elapsed()), draw))
}

/// The exit as the loop calls it after each step (WRITE-7): none while no quit is asked. The
/// deadline of the first call of a quit holds across the calls of the loop while the quit stays
/// asked; a call with no quit clears it, so the next quit has a limit of its own (S76-2).
pub async fn leaving(app: &mut App, executor: &mut Executor, results: &mut UnboundedReceiver<Msg>, (deadline, limit): (&mut Option<std_time::Instant>, Duration), steps: (impl FnMut(&mut App, &Executor, Msg), impl FnMut(&mut App, &Executor) -> bool), draw: impl FnMut(&mut App, &Executor)) -> Option<Exit> {
    if !query::quit(app) {
        *deadline = None;
        return None;
    }
    let until = *deadline.get_or_insert_with(|| std_time::Instant::now() + limit);
    Some(exit(app, executor, results, until, steps, draw).await)
}

/// Waits for the writes of the exit, with the limit `limit`: `step` gives a message to the core
/// and does its commands, `draw` draws the screen, which shows "saving…".
pub async fn leave(app: &mut App, results: &mut UnboundedReceiver<Msg>, limit: Duration, mut step: impl FnMut(&mut App, Msg), mut draw: impl FnMut(&mut App)) -> Left {
    let end = tokio_time::Instant::now() + limit;
    draw(app);
    while !cli::writes_done(app) {
        match tokio_time::timeout_at(end, results.recv()).await {
            Ok(Some(msg)) => step(app, msg),
            _ => break,
        }
        if !query::quit(app) {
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
pub fn end(app: &mut App, executor: &mut Executor, limit: Duration, draw: impl FnMut(&mut App, &Executor)) -> Option<String> {
    let change = executor.finish(limit);
    ended(app, executor, change, draw)
}

/// The end after the executor finished with `change` that did not end: the message of what the
/// exit gave up, also on the screen.
fn ended(app: &mut App, executor: &mut Executor, change: Option<&'static str>, draw: impl FnMut(&mut App, &Executor)) -> Option<String> {
    let moves = moves_of(app, change);
    // The writes that the lane held behind a command that did not end never ran (B4B-173).
    let unsent = executor.writes_not_sent();
    told(app, executor, given_up(app, change, moves, &unsent), draw)
}

/// The message `why` of what the exit gave up, also on the screen; the executor gives up what
/// still runs.
fn told(app: &mut App, executor: &mut Executor, why: Option<String>, mut draw: impl FnMut(&mut App, &Executor)) -> Option<String> {
    let why = why?;
    // The words go to the status bar as a message, in a full step of the core: with a quit asked
    // earlier the step asks for what follows the state too, and these commands have no executor
    // to go to: it ends.
    let _late = step::update(app, Msg::Status(status::Msg::Say(why.clone())), clock::now());
    // The telemetry ended in `finish`: this draw has no measurement by design. On the quit the
    // writer of the frames ended before, so the draw stops before its view (S81-19).
    draw(app, executor);
    executor.give_up();
    Some(why)
}

/// What the exit gave up: the writes that run, the moves that wait, or else the change of the
/// command in order that did not end. When the commands in order all ended, a move that went to
/// the runtime is done and only a held move is not. Only a write leaves a backup (S76-38).
fn given_up(app: &App, change: Option<&'static str>, moves: Vec<String>, unsent: &[PathBuf]) -> Option<String> {
    // A write that waits for the answer of a move, or that the end of a way out did not send,
    // never went to the runtime: no backup holds its text, which is not saved (B4B-91, B4B-120).
    let held = query::docs(app).writes_held_by_moves();
    let not_sent = |p: &PathBuf| held.iter().any(|(path, _)| path == p) || unsent.contains(p);
    let mut names: Vec<String> = query::docs(app).writes().view().running.iter().filter(|p| !not_sent(p)).map(|p| p.display().to_string()).collect();
    names.sort();
    // Each text is named once: the saves of the names of a note wait under one name (B4B-191).
    let once: Vec<_> = held.iter().enumerate().filter(|(at, (path, _))| !held[..*at].iter().any(|(earlier, _)| earlier == path)).map(|(_, write)| write).collect();
    let mut unsent: Vec<&PathBuf> = unsent.iter().filter(|p| !once.iter().any(|(path, _)| path == *p)).collect();
    unsent.sort();
    unsent.dedup();
    let mut held: Vec<String> = once.iter().map(|(path, (old, new))| format!("the text of {} is not saved: it waited for the move of {} to {}", path.display(), old.display(), new.display())).collect();
    held.extend(unsent.iter().map(|path| format!("the text of {} is not saved: zendo ended before its write", path.display())));
    let ended = ended_before(names, change, moves);
    match (ended, held.is_empty()) {
        (ended, true) => ended,
        (Some(ended), false) => Some(format!("{ended}; {}", held.join("; "))),
        (None, false) => Some(format!("zendo ended, and {}", held.join("; "))),
    }
}

/// The words of the writes that run, the moves that wait, or else the change of the command in
/// order that did not end.
fn ended_before(names: Vec<String>, change: Option<&'static str>, moves: Vec<String>) -> Option<String> {
    let writes = (!names.is_empty()).then(|| format!("the write of {}", names.join(", ")));
    let named: Vec<String> = writes.clone().into_iter().chain(moves).collect();
    let what = if named.is_empty() { change?.to_string() } else { named.join(" and ") };
    let backup = writes.is_some() || change == Some("the write of a document");
    let words = if backup { ": a file written in place keeps its backup name~~ for the next start" } else { "" };
    Some(format!("zendo ended before {what} ended{words}"))
}

/// The moves that the exit gives up, with their two names: when the commands in order all ended,
/// only a held move (S76-38).
fn moves_of(app: &App, change: Option<&'static str>) -> Vec<String> {
    query::docs(app).moves_waiting(change.is_some()).into_iter().map(|(old, new)| format!("the move of {} to {}", old.display(), new.display())).collect()
}

/// What a way out gave up, and the texts whose write failed or that a backup stopped, which are
/// not saved (FAIL-2, B4B-40, B4B-60).
fn way_out_words(app: &App, change: Option<&'static str>, moves: Vec<String>, unsent: &[PathBuf]) -> Option<String> {
    let names = |paths: Vec<PathBuf>| {
        let mut names: Vec<String> = paths.iter().map(|path| path.display().to_string()).collect();
        names.sort();
        (!names.is_empty()).then(|| names.join(", "))
    };
    let failed = names(query::docs(app).writes().view().failed);
    // Each text that a backup stopped waits for the choice of a version (WRITE-26, B4B-81).
    let stopped = names(query::docs(app).texts_in_no_file());
    let not_saved: Vec<String> = [failed.map(|f| format!("the write of {f} failed: its text is not saved")), stopped.map(|s| format!("the text of {s} waits for the choice of a version: it is not saved"))].into_iter().flatten().collect();
    let not_saved = (!not_saved.is_empty()).then(|| not_saved.join("; "));
    match (given_up(app, change, moves, unsent), not_saved) {
        (Some(ended), Some(not_saved)) => Some(format!("{ended}; {not_saved}")),
        (ended, not_saved) => ended.or(not_saved.map(|not_saved| format!("zendo ended, and {not_saved}"))),
    }
}

/// A way out of the loop with no exit, as an error of the draw: the text that waits for its
/// autosave and the text of a failed write go to the writer, as at a quit (B4B-2), unless the quit
/// asked for its writes already (B4B-21); the executor ends within the time limit, and the model
/// takes the answers of the writes from `results`, so that `given_up` gets only what the exit gave
/// up, with the moves that waited and the texts whose write failed, and the last sync of the notes
/// waits for the next start only then (WRITE-7, FAIL-2, S76-10, B4B-20, B4B-40, B4B-41). A result with no error changes nothing. A panic does no step of the model, which the
/// panic can have left half changed: the executor does the writes that were asked before it.
pub fn way_out<T, E>(result: Result<T, E>, app: &mut App, executor: &mut Executor, results: &mut UnboundedReceiver<Msg>, given_up: &mut Option<String>) -> Result<T, E> {
    if result.is_err() {
        // The core quits unless the quit asked for its writes already (B4B-21). The message is a
        // full step of the core: also with a quit asked earlier, its commands are those of a step,
        // the asks that follow the state, which go to the executor before it ends.
        let saves = step::update(app, Msg::leaving(leaving::Msg::way_out()), clock::now());
        saves.into_iter().for_each(|command| executor.run(command));
        let end = std_time::Instant::now() + super::EXIT_LIMIT;
        let change = executor.finish(super::EXIT_LIMIT);
        // The moves that wait now: the answer of a move can release a held move, whose command no
        // executor takes any more, so the moves are read before the model takes the answers
        // (B4B-41). Each answer goes to the model, also of a new note on its free name and of a
        // backup that stops a write (B4B-60). The held moves before the answers; after the
        // answers, the sent moves that still wait, when a command did not end (B4B-80).
        let held = moves_of(app, None);
        let late = drained(app, results);
        // A save that an answer released goes to the writer now, within the one limit (B4B-120).
        let mut unsent = late_writes(app, executor, results, late, end);
        // The writes that the lane held behind a command that did not end never ran (B4B-173).
        unsent.extend(executor.writes_not_sent());
        // A held move that went back with a refusal waits no more: the words after the exit name
        // the refusal (B4B-95).
        let waiting = moves_of(app, Some("a command"));
        let mut moves: Vec<String> = held.into_iter().filter(|move_| waiting.contains(move_)).collect();
        moves.extend(moves_of(app, change).into_iter().filter(|still| !moves.contains(still)).collect::<Vec<_>>());
        let why = way_out_words(app, change, moves, &unsent);
        *given_up = told(app, executor, why, |_, _| {});
    }
    result
}

/// The answers that wait go to the model; the commands of their steps.
fn drained(app: &mut App, results: &mut UnboundedReceiver<Msg>) -> Vec<app::Cmd> {
    iter::from_fn(|| results.try_recv().ok()).flat_map(|msg| step::update(app, msg, clock::now())).collect()
}

/// The commands of the files among `late`, the commands of the steps of the answers after the end
/// of the executor: a move that the answer of the move before it released, and a save that the
/// answer of its move released (B4B-120, B4B-141). The executor does them in their order until
/// `end`, and their answers go to the model, round after round, so that a chain of moves ends
/// when there is time; the other commands have no executor to go to. The paths of the writes
/// that did not go.
fn late_writes(app: &mut App, executor: &Executor, results: &mut UnboundedReceiver<Msg>, mut late: Vec<app::Cmd>, end: std_time::Instant) -> Vec<PathBuf> {
    use crate::core::app::{Cmd, FileOp, SafeCmd};
    let of_files = |cmd: &Cmd| matches!(cmd, Cmd::Docs(docs::Cmd::Writes(_)) | Cmd::Safe(SafeCmd::NoteFollowed { .. }) | Cmd::File(FileOp::Move { .. }));
    // Each round does what the answers of the round before released; a chain has a round for each
    // of its moves and one for the saves.
    for _ in 0..16 {
        let now: Vec<Cmd> = late.into_iter().filter(of_files).collect();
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
    late.iter().filter_map(|cmd| writer::write_path(cmd).cloned()).collect()
}

/// What the terminal shows after an exit that gave up `why`: the notes sync waits for the next
/// start only when a notes repo is set (S76-5).
pub fn last_words(why: &str, notes: bool) -> String {
    let sync = if notes { "; the notes sync at the next start" } else { "" };
    format!("zendo: {why}{sync}")
}

#[cfg(test)]
#[path = "exit_tests.rs"]
mod tests;
