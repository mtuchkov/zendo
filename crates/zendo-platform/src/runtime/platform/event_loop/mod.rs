//! The loop of the platform on the terminal: input on its own thread, one draw for all waiting
//! input, the output of the Claude Code sessions, and the terminal modes. It runs a `Program`; the
//! binding at the runtime root gives it the app (`runtime::terminal`, PILLAR-12).

pub mod budget;
pub mod clock;
pub mod digest;
pub mod exit;
pub mod frames;
pub mod tty;

use super::{program, route};
#[cfg(test)]
use super::{test_program, test_route};

#[path = "terminal_caret.rs"]
mod caret;
#[path = "terminal_crash.rs"]
mod crash;
#[path = "terminal_effects.rs"]
mod effects;
#[path = "terminal_frame.rs"]
mod frame;
#[path = "terminal_input.rs"]
pub mod input;
#[path = "terminal_modes.rs"]
mod modes;
#[path = "terminal_panic.rs"]
mod panic;

pub use effects::run as executor_run;
pub use effects::{Effect, Read};
use frame::{Redraw, Screen, draw, open_screen, shown, written};
pub use input::{Input, spawn_input};
pub use modes::{kitty, terminal_off, terminal_on};
pub use panic::Restore;

use crate::core::shared::At;
use crate::runtime::platform::Executor;
use crate::runtime::platform::program::{MsgOf, Program, Told};
use crate::runtime::platform::route::Route;
use anyhow::Result;
use ratatui::backend::Backend;
use ratatui::crossterm::event::Event;
use ratatui::layout::Size;
use std::cell::RefCell;
use std::fmt::Debug;
use std::io::Write;
use std::time::{Duration, Instant};
use std::{iter, mem};
use tokio::sync::mpsc;
use tokio::time;

/// The loop of the program `app` on the terminal `term`, whose other bytes go to `out`, which the
/// writer holds as `hold` says. `begin` gives the executor, made with the channel of the results,
/// once the bytes of the loop go to the writer, and the messages of the start, which go to the
/// program once the executor ran the first commands. `given_up` gets what an exit gave up, for the
/// terminal after it (S76-5).
pub async fn run_on<B: Backend<Error: 'static> + Send + 'static, P: Program>(
    (term, out, hold): (
        ratatui::Terminal<B>,
        impl Write + Send + 'static,
        frames::Hold,
    ),
    app: &mut P,
    keys: &mut mpsc::UnboundedReceiver<Input>,
    begin: impl FnOnce(&P, mpsc::UnboundedSender<MsgOf<P>>) -> (Executor<P::Route>, Vec<MsgOf<P>>),
    given_up: &mut Option<String>,
) -> Result<()> {
    let (results_tx, mut results) = mpsc::unbounded_channel();
    let size = term.size().ok();
    let mut screen = open_screen((term, out, hold));
    let (mut executor, started) = begin(app, results_tx);
    send_all(app, &executor, started);
    told_the_terminal(app, &executor, size);
    // A service of the runtime has messages: the find panel has results (ADR 0017).
    let served = executor.wake();
    let printed = executor.printed();
    // A change in order ended: a quit that waits for it looks again (WRITE-7).
    let change_ended = executor.change_ended();
    // The screen draws after a message, and when the view asked for one more frame (ASYNC-2).
    let (mut dirty, mut frame_at, mut ticked) = (true, None, time::Instant::now());
    // The next draw is only one more frame of an animation: no message came (VIEW-10).
    let mut animates = false;
    // A terminal printed: its screen comes to the model at this time, at most each `SCREEN_GAP`;
    // the services did the work of their times last at `kept`.
    let (mut screens_at, mut screened, mut kept) = (None, ticked, ticked);
    loop {
        if mem::take(&mut dirty) {
            let why = if mem::take(&mut animates) {
                Redraw::Frame
            } else {
                Redraw::Messages
            };
            let drawn = draw(&mut screen, app, &executor, why);
            exit::way_out(drawn, app, &mut executor, &mut results, given_up)?;
            frame_at = app.frame_wait().map(|wait| time::Instant::now() + wait);
        }
        if leaves(
            &mut screen,
            app,
            (&mut executor, &mut results),
            (given_up, &mut dirty),
        ) {
            return Ok(());
        }
        if dirty {
            continue;
        }
        // The sources follow the subscriptions of the model as it is now (SUB-2).
        subscribe(app, &executor);
        let (wake, due) = next_times(app, &executor, (ticked, kept));
        #[cfg(any(test, feature = "testing"))]
        if let Some(watch) = testing::watcher() {
            watch.waits(
                [wake, due, frame_at, screens_at],
                kept,
                screen.writes.on_way(),
            );
        }
        tokio::select! {
            Some(msg) = results.recv() => dirty = on_results(app, &executor, msg, &mut results),
            report = screen.reports.recv() => dirty = reported(app, &executor, &mut screen.writes, report),
            Some(e) = keys.recv() => dirty = on_inputs(app, &executor, e, keys),
            // A terminal printed: the model gets its screen, one snapshot for a burst of output,
            // so that a program that floods its terminal does not hold the keys (ASYNC-2).
            _ = printed.notified(), if screens_at.is_none() => screens_at = Some((screened + SCREEN_GAP).max(time::Instant::now())),
            _ = time::sleep_until(screens_at.unwrap_or(ticked)), if screens_at.is_some() => {
                (screens_at, screened) = (None, time::Instant::now());
                dirty = send_all(app, &executor, executor.screens());
            },
            _ = served.notified() => dirty = send_all(app, &executor, executor.service_messages()),
            // A change in order that the program waits for ended: its answer, sent before, goes to
            // the program first, and then the exit looks again (WRITE-7, WRITE-42, WRITE-43).
            _ = change_ended.notified(), if app.quit() => dirty = send_all(app, &executor, iter::from_fn(|| results.try_recv().ok())),
            // A service writes at its time: the log, the digest of a minute (TELEM-8, ASYNC-1).
            _ = time::sleep_until(due.unwrap_or(ticked)), if due.is_some() => (kept, ()) = (time::Instant::now(), executor.housekeep()),
            // The model waits for this time: one timer message (VIEW-11, KEYMAP-9).
            _ = time::sleep_until(wake.unwrap_or(ticked)), if wake.is_some() => {
                ticked = time::Instant::now();
                let tick = app.message(Told::Tick);
                dirty = send_all(app, &executor, [tick]);
            },
            // Something on the screen moves with the time: one more frame, with no message
            // (VIEW-9, SUB-9).
            _ = time::sleep_until(frame_at.unwrap_or(ticked)), if frame_at.is_some() => (dirty, animates) = (true, true),
        }
        // The messages of this turn draw nothing: the next cycle starts at a message that draws
        // (BUDGET-2).
        if !dirty {
            executor.waits();
        }
    }
}

/// The sources follow the subscriptions of the model as it is now (SUB-2).
fn subscribe<P: Program>(app: &P, executor: &Executor<P::Route>) {
    let subs = app.subscriptions();
    #[cfg(any(test, feature = "testing"))]
    if let Some(watch) = testing::recorder() {
        watch.subs(subs.iter().map(|sub| format!("{sub:?}")).collect());
    }
    executor.subscribe(&subs);
}

/// The writer wrote a frame: no new frame for it (FRAME-6, FRAME-7). A writer that is gone ends
/// the loop at the next draw, now (S81-12). True when the loop draws.
fn reported<P: Program>(
    app: &mut P,
    executor: &Executor<P::Route>,
    writes: &mut frame::Writes<P::Hits>,
    report: Option<frames::Written>,
) -> bool {
    match report {
        Some(frame) => {
            written(app, executor, writes, frame, chrono::Utc::now());
            false
        }
        None => true,
    }
}

/// The longest wait of the exit for the last frame: a terminal that blocks does not take the time
/// of the exit from the commands (FRAME-8, WRITE-7).
const LAST_WRITE: Duration = Duration::from_millis(500);
/// The least time between two snapshots of the screens of the terminals.
const SCREEN_GAP: Duration = Duration::from_millis(30);
/// The least time between two timer messages: a deadline that the core does not move cannot
/// make the loop spin.
pub const TIMER_GAP: Duration = Duration::from_millis(20);

/// Each message goes to the core. True when there was one: the screen draws again.
fn send_all<P: Program>(
    app: &mut P,
    executor: &Executor<P::Route>,
    messages: impl IntoIterator<Item = MsgOf<P>>,
) -> bool {
    messages
        .into_iter()
        .map(|msg| send(app, executor, msg))
        .count()
        > 0
}

/// One result, and what else is here, so that the text that the agent streams draws in one
/// frame.
fn on_results<P: Program>(
    app: &mut P,
    executor: &Executor<P::Route>,
    first: MsgOf<P>,
    results: &mut mpsc::UnboundedReceiver<MsgOf<P>>,
) -> bool {
    send(app, executor, first);
    for _ in 0..RESULTS_AT_ONCE {
        match results.try_recv() {
            Ok(msg) => send(app, executor, msg),
            Err(_) => break,
        }
    }
    true
}

/// One input event, and the ones that are here within 12 ms: a trackpad sends a burst of scroll
/// events, and the screen draws once for them.
fn on_inputs<P: Program>(
    app: &mut P,
    executor: &Executor<P::Route>,
    first: Input,
    keys: &mut mpsc::UnboundedReceiver<Input>,
) -> bool {
    on_input(app, executor, first);
    let until = Instant::now() + Duration::from_millis(12);
    while !app.quit() && Instant::now() < until {
        match keys.try_recv() {
            Ok(e) => on_input(app, executor, e),
            Err(_) => break,
        }
    }
    true
}

/// An input event becomes a message with the time at which the input thread read it: the time
/// of its actions starts there (RESP-1, MSG-3).
fn on_input<P: Program>(app: &mut P, executor: &Executor<P::Route>, input: Input) {
    let msg = app.message(Told::Input(input.event));
    send_at(app, executor, msg, clock::at(input.read));
}

/// A message of the runtime itself, with the time of now.
fn send<P: Program>(app: &mut P, executor: &Executor<P::Route>, msg: MsgOf<P>) {
    send_at(app, executor, msg, clock::now());
}

/// A message with its time: each `update` of the loop goes through here, the one place that
/// measures it (BUDGET-2).
fn send_at<P: Program>(app: &mut P, executor: &Executor<P::Route>, msg: MsgOf<P>, at: At) {
    #[cfg(any(test, feature = "testing"))]
    let seen = testing::recorder().map(|watch| (format!("{msg:?}"), watch.state_of(app)));
    let (kind, started) = (<P::Route as Route>::kind(&msg), budget::start());
    let commands = of_core(app.update(msg, at));
    #[cfg(any(test, feature = "testing"))]
    if let Some(watch) = testing::watcher() {
        watch.updated(app, seen, kind);
    }
    executor.updated(kind, (started, budget::end()));
    executor_run(app, executor, commands, P::ring);
}

/// The commands that a step of the core returned, as they leave the core: a test records them
/// there, so that a command that the runtime adds after it is not one of the core (CORE-3).
fn of_core<C: Debug>(commands: Vec<C>) -> Vec<C> {
    #[cfg(any(test, feature = "testing"))]
    if let Some(watch) = testing::recorder() {
        watch.asked(commands.iter().map(|cmd| format!("{cmd:?}")).collect());
    }
    commands
}

/// The time of the next timed change of the model and of the next work of the services that is
/// due; two timer messages are never closer than `TIMER_GAP`, after `ticked` and `kept`.
fn next_times<P: Program>(
    app: &P,
    executor: &Executor<P::Route>,
    (ticked, kept): (time::Instant, time::Instant),
) -> (Option<time::Instant>, Option<time::Instant>) {
    let wake = app
        .next_wake()
        .map(|at| time::Instant::from_std(at).max(ticked + TIMER_GAP));
    let due = executor
        .due()
        .map(|at| time::Instant::from_std(at).max(kept + TIMER_GAP));
    (wake, due)
}

/// The most results that the loop takes before it draws again.
const RESULTS_AT_ONCE: usize = 256;

/// At a quit, the exit of `runtime::platform::exit` in its order: while the program says that the
/// quit waits for writes or for a change in order, the loop goes on and draws; then the steps of
/// the quit, which the message of the exit asks for and the query `quits` answers (CORE-3), then
/// the rest of the commands in order within one limit (WRITE-7). A write that fails keeps zendo
/// open. True when the program ends; `given_up` gets what the exit gave up, for the terminal after
/// it (S76-5); `dirty` is set when the exit told the program something, so that the screen draws.
fn leaves<P: Program>(
    screen: &mut Screen<P::Hits>,
    app: &mut P,
    (executor, results): (
        &mut Executor<P::Route>,
        &mut mpsc::UnboundedReceiver<MsgOf<P>>,
    ),
    (given_up, dirty): (&mut Option<String>, &mut bool),
) -> bool {
    let screen = RefCell::new(screen);
    // A new fact of the changes in order, or steps of the quit that keep zendo open, draw; steps
    // that wait for a fact of the runtime do not, so the loop waits for that fact. The answers
    // that wait go before a fact (WRITE-46).
    let tell = |app: &mut P, executor: &Executor<P::Route>, told: Told| {
        let fact = matches!(told, Told::InOrder(_));
        let each = |app: &mut P, msg| send(app, executor, msg);
        exit::told_after_answers(app, executor, told, results, each);
        *dirty |= fact || !app.quit();
    };
    // The program ends: the last frame is written within its limit, and its write is in the
    // telemetry before the telemetry ends (FRAME-8).
    let finish = |app: &mut P, executor: &Executor<P::Route>| {
        screen.borrow_mut().finish(app, executor, LAST_WRITE);
    };
    let paint = |app: &mut P, executor: &Executor<P::Route>| {
        drop(draw(
            &mut screen.borrow_mut(),
            app,
            executor,
            Redraw::Messages,
        ))
    };
    match exit::leaving(app, executor, (tell, finish), paint) {
        Some(exit::Exit::Ends(why)) => {
            *given_up = why;
            true
        }
        None | Some(exit::Exit::Waits | exit::Exit::Stays) => false,
    }
}

/// The first size of the terminal, each later one comes as an event (LAYOUT-4); then its keyboard
/// protocol, so that the first fit has that size.
fn told_the_terminal<P: Program>(app: &mut P, executor: &Executor<P::Route>, size: Option<Size>) {
    if let Some(size) = size {
        let resize = app.message(Told::Input(Event::Resize(size.width, size.height)));
        send(app, executor, resize);
    }
    let keyboard = app.message(Told::Keyboard { legacy: !kitty() });
    send(app, executor, keyboard);
}

/// What watches the loop in a test of the program: the recorder of the scenarios and the waits.
#[cfg(any(test, feature = "testing"))]
use super::testing;
