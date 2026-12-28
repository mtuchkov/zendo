//! The exit (WRITE-7): first the steps of the quit run once. While the program says that the quit
//! waits for its writes, for a change in order or for the services that stop, the loop goes on: it
//! draws, and takes the answers, the keys and the times, which the program judges. A write that
//! fails at the exit keeps zendo open with its text not saved (WRITE-3, FAIL-1). At the end the
//! executor gets one time limit (WRITE-53); a write that does not end in it is given up: a write in
//! place that stops keeps the backup of the file, which the next start reconciles (FAIL-7,
//! WRITE-23).
use tokio::sync::mpsc::UnboundedReceiver;

use super::program::{CmdOf, MsgOf, Program, Told};
use super::route::Route;
use crate::runtime::platform::clock;
use crate::runtime::platform::{EXIT_LIMIT, Executor};
use std::path::PathBuf;
use std::time::Duration;
use std::{iter, time as std_time};

/// What the exit did.
#[derive(Debug, PartialEq, Eq)]
pub enum Exit {
    /// The quit waits for writes or for a change in order: the loop goes on (WRITE-7).
    Waits,
    /// The steps of the quit keep zendo open, or wait for a fact of the runtime.
    Stays,
    /// The program ends; the message of what the exit gave up, for the terminal after it.
    Ends(Option<String>),
}

/// The exit in its order (WRITE-7), as the loop calls it after each step while a quit is asked:
/// `tell` gives the program a message in a step of the loop. First the steps of the quit, once,
/// with the question about the sessions that run, which can keep zendo open (S76-6). Then the
/// program gets the fact whether a change in order waits, at least once after the steps and when
/// it changed, and the count of the programs that stop after the notice that the program gave
/// (WRITE-46). While the program says that the quit waits, the loop goes on and takes no input but
/// for the window of the quit or a question on top (WRITE-55). Then `finish` ends the writer of the
/// frames, and the executor gets one time limit for the rest (S76-2, WRITE-53).
pub fn exit<P: Program>(
    app: &mut P,
    executor: &mut Executor<P::Route>,
    (mut tell, finish): (
        impl FnMut(&mut P, &Executor<P::Route>, Told),
        impl FnOnce(&mut P, &Executor<P::Route>),
    ),
    draw: impl FnMut(&mut P, &Executor<P::Route>),
) -> Exit {
    if !app.quits() {
        tell(app, executor, Told::Settle);
        if !app.quits() {
            return Exit::Stays;
        }
    }
    // The program gives the notice to the services as a command once its writes ended, and
    // waits while they stop (WRITE-46, CORE-3).
    if waits(app, executor, &mut tell) {
        return Exit::Waits;
    }
    finish(app, executor);
    Exit::Ends(end(app, executor, EXIT_LIMIT, draw))
}

/// The program gets the fact of the changes in order when it changed; true while it says that
/// the quit waits.
fn waits<P: Program>(
    app: &mut P,
    executor: &Executor<P::Route>,
    tell: &mut impl FnMut(&mut P, &Executor<P::Route>, Told),
) -> bool {
    if !in_order(app, executor, tell) {
        return true;
    }
    // After the notice the program gets the count once, also when no work stops: it knows then
    // that the services ended (WRITE-46).
    if let Some(stopping) = executor
        .stopping()
        .filter(|count| app.stopping() != Some(*count))
    {
        tell(app, executor, Told::Stopping(stopping));
        if app.in_order().is_none() {
            return true;
        }
    }
    app.exit_waits()
}

/// The fact of the changes in order goes to the program when it changed, and at least once after
/// the steps of the quit; true when the program has it then. A step that the fact gave can return
/// a change in order of its own, whose answer the loop has not taken yet: the fact of the program
/// is old again, so the exit does not ask whether the quit waits, and the next round tells the
/// fact again (WRITE-46, CORE-3).
fn in_order<P: Program>(
    app: &mut P,
    executor: &Executor<P::Route>,
    tell: &mut impl FnMut(&mut P, &Executor<P::Route>, Told),
) -> bool {
    let in_order = executor.changes_wait();
    if app.in_order() != Some(in_order) {
        tell(app, executor, Told::InOrder(in_order));
    }
    app.in_order().is_some()
}

/// The loop gives the program `told` through `send`. A fact of the changes in order goes after
/// each answer that waits in `results`, in its order, and is read again after them: the lane sends
/// the answer of a change before it says that no change runs, and the step of an answer can start
/// a new change. The fact goes once a reading finds no answer after it; after a few rounds with
/// answers it does not go, and the next round of the exit tells it (WRITE-43, WRITE-46, COMP-6).
pub fn told_after_answers<P: Program>(
    app: &mut P,
    executor: &Executor<P::Route>,
    told: Told,
    results: &mut UnboundedReceiver<MsgOf<P>>,
    mut send: impl FnMut(&mut P, MsgOf<P>),
) {
    if !matches!(told, Told::InOrder(_)) {
        let msg = app.message(told);
        return send(app, msg);
    }
    for _ in 0..4 {
        let in_order = executor.changes_wait();
        let answers: Vec<MsgOf<P>> = iter::from_fn(|| results.try_recv().ok()).collect();
        if answers.is_empty() {
            let fact = app.message(Told::InOrder(in_order));
            return send(app, fact);
        }
        answers.into_iter().for_each(|answer| send(app, answer));
    }
}

/// The exit as the loop calls it after each step (WRITE-7): none while no quit is asked.
pub fn leaving<P: Program>(
    app: &mut P,
    executor: &mut Executor<P::Route>,
    steps: (
        impl FnMut(&mut P, &Executor<P::Route>, Told),
        impl FnOnce(&mut P, &Executor<P::Route>),
    ),
    draw: impl FnMut(&mut P, &Executor<P::Route>),
) -> Option<Exit> {
    app.quit().then(|| exit(app, executor, steps, draw))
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
    if result.is_err() {
        // The core quits unless the quit asked for its writes already (B4B-21). The message is a
        // full step of the core: also with a quit asked earlier, its commands are those of a step,
        // the asks that follow the state, which go to the executor before it ends.
        let way_out = app.message(Told::WayOut);
        let saves = app.update(way_out, clock::now());
        saves.into_iter().for_each(|command| executor.run(command));
        let end = std_time::Instant::now() + EXIT_LIMIT;
        let change = executor.finish(EXIT_LIMIT);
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
