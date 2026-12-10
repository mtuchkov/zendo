//! The terminal loop of the runtime: input on its own thread, one draw for all waiting input, the
//! output of the Claude Code sessions, and the terminal modes.

#[path = "terminal_caret.rs"]
mod caret;
#[path = "terminal_effects.rs"]
mod effects;
#[path = "terminal_frame.rs"]
mod frame;
#[path = "terminal_modes.rs"]
mod modes;
#[path = "terminal_panic.rs"]
mod panic;
#[path = "terminal_sound.rs"]
mod sound;

#[path = "terminal_start.rs"]
mod start;

pub use modes::{kitty, terminal_off, terminal_on};
pub use panic::Restore;
pub use start::{Input, Start, spawn_input};
use start::{begin, open_screen, started, tell_the_sync, told_the_terminal};
use effects::run as executor_run;
use frame::{Redraw, Screen, draw, shown, written};

use crate::core::app::{App, Msg};
use crate::runtime::{EXIT_LIMIT, Executor, clock};
use anyhow::Result;
use ratatui::crossterm::event::Event;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// The turns of the loops of this process: a test sees that an idle loop does not wake (ASYNC-1).
#[cfg(test)]
static TURNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The way the loop gets its executor: the one of the program, or one of a test.
pub(super) type Begin = fn(&App, &mut Start, mpsc::UnboundedSender<Msg>) -> Executor;

/// The loop of the program on the terminal `term`, which a writer of the frames takes over
/// (FRAME-1) through a terminal of its own (FAIL-8, S81-1): the terminal of ratatui writes
/// nothing more.
pub async fn run(term: ratatui::DefaultTerminal, app: &mut App, keys: &mut mpsc::UnboundedReceiver<Input>, start: &mut Start) -> Result<()> {
    drop(term);
    run_on(crate::runtime::tty::writer_terminal(&Restore::given())?, app, keys, start, begin).await
}

/// The loop on the terminal `term`, whose other bytes go to `out`, which the writer holds as
/// `hold` says, with the executor of `begin`.
pub(super) async fn run_on<B: ratatui::backend::Backend<Error: 'static> + Send + 'static>((term, out, hold): (ratatui::Terminal<B>, impl std::io::Write + Send + 'static, crate::runtime::frames::Hold), app: &mut App, keys: &mut mpsc::UnboundedReceiver<Input>, start: &mut Start, begin: Begin) -> Result<()> {
    start.first.extend(started(app));
    let (results_tx, mut results) = mpsc::unbounded_channel();
    tell_the_sync(start, &results_tx);
    let size = term.size().ok();
    let mut screen = open_screen((term, out, hold));
    let mut executor = begin(app, start, results_tx);
    told_the_terminal(app, &executor, size);
    // A service of the runtime has messages: the find panel has results (ADR 0017).
    let served = executor.wake();
    let printed = executor.printed();
    // The screen draws after a message, and when the view asked for one more frame (ASYNC-2).
    let (mut dirty, mut frame_at, mut ticked) = (true, None, tokio::time::Instant::now());
    // The next draw is only one more frame of an animation: no message came (VIEW-10).
    let mut animates = false;
    // A terminal printed: its screen comes to the model at this time, at most each `SCREEN_GAP`;
    // the services did the work of their times last at `kept`.
    let (mut screens_at, mut screened, mut kept) = (None, ticked, ticked);
    // The end of the time limit of a quit that runs (WRITE-7, S76-2).
    let mut exit_deadline = None;
    loop {
        if std::mem::take(&mut dirty) {
            let why = if std::mem::take(&mut animates) { Redraw::Frame } else { Redraw::Messages };
            crate::runtime::exit::way_out(draw(&mut screen, app, &executor, why), app, &mut executor, &mut results, &mut start.given_up)?;
            frame_at = crate::core::app::wake::frame_wait(app).map(|wait| tokio::time::Instant::now() + wait);
        }
        if leaves(&mut screen, app, &mut executor, &mut results, (&mut start.given_up, &mut exit_deadline)).await {
            return Ok(());
        }
        if dirty {
            continue;
        }
        // The sources follow the subscriptions of the model as it is now (SUB-2).
        subscribe(app, &executor);
        // The time of the next timed change of the model; two timer messages are never closer
        // than `TIMER_GAP`.
        let wake = crate::core::app::wake::next_wake(app).map(|at| tokio::time::Instant::from_std(at).max(ticked + TIMER_GAP));
        let due = executor.due().map(|at| tokio::time::Instant::from_std(at).max(kept + TIMER_GAP));
        tokio::select! {
            Some(msg) = results.recv() => dirty = on_results(app, &executor, msg, &mut results),
            report = screen.reports.recv() => dirty = reported(app, &executor, &mut screen.writes, report),
            Some(e) = keys.recv() => dirty = on_inputs(app, &executor, e, keys),
            // A terminal printed: the model gets its screen, one snapshot for a burst of output,
            // so that a program that floods its terminal does not hold the keys (ASYNC-2).
            _ = printed.notified(), if screens_at.is_none() => screens_at = Some((screened + SCREEN_GAP).max(tokio::time::Instant::now())),
            _ = tokio::time::sleep_until(screens_at.unwrap_or(ticked)), if screens_at.is_some() => {
                (screens_at, screened) = (None, tokio::time::Instant::now());
                dirty = send_all(app, &executor, executor.screens());
            },
            _ = served.notified() => dirty = send_all(app, &executor, executor.service_messages()),
            // A service writes at its time: the log, the digest of a minute (TELEM-8, ASYNC-1).
            _ = tokio::time::sleep_until(due.unwrap_or(ticked)), if due.is_some() => (kept, ()) = (tokio::time::Instant::now(), executor.housekeep()),
            // The model waits for this time: one timer message (VIEW-11, KEYMAP-9).
            _ = tokio::time::sleep_until(wake.unwrap_or(ticked)), if wake.is_some() => {
                ticked = tokio::time::Instant::now();
                dirty = send_all(app, &executor, [Msg::Tick]);
            },
            // Something on the screen moves with the time: one more frame, with no message
            // (VIEW-9, SUB-9).
            _ = tokio::time::sleep_until(frame_at.unwrap_or(ticked)), if frame_at.is_some() => (dirty, animates) = (true, true),
        }
        #[cfg(test)]
        TURNS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        // The messages of this turn draw nothing: the next cycle starts at a message that draws
        // (BUDGET-2).
        if !dirty {
            executor.waits();
        }
    }
}

/// The sources follow the subscriptions of the model as it is now (SUB-2).
fn subscribe(app: &App, executor: &Executor) {
    let subs = crate::core::app::sub::subscriptions(app);
    #[cfg(test)]
    scenario::record(|| scenario::Did::Subs(subs.iter().map(|sub| format!("{sub:?}")).collect()));
    executor.subscribe(&subs);
}

/// The writer wrote a frame: no new frame for it (FRAME-6, FRAME-7). A writer that is gone ends
/// the loop at the next draw, now (S81-12). True when the loop draws.
fn reported(app: &mut App, executor: &Executor, writes: &mut frame::Writes, report: Option<crate::runtime::frames::Written>) -> bool {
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
const TIMER_GAP: Duration = Duration::from_millis(20);

/// Each message goes to the core. True when there was one: the screen draws again.
fn send_all(app: &mut App, executor: &Executor, messages: impl IntoIterator<Item = Msg>) -> bool {
    messages.into_iter().map(|msg| send(app, executor, msg)).count() > 0
}

/// One result, and what else is here, so that the text that the agent streams draws in one
/// frame.
fn on_results(app: &mut App, executor: &Executor, first: Msg, results: &mut mpsc::UnboundedReceiver<Msg>) -> bool {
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
fn on_inputs(app: &mut App, executor: &Executor, first: Input, keys: &mut mpsc::UnboundedReceiver<Input>) -> bool {
    on_input(app, executor, first);
    let until = Instant::now() + Duration::from_millis(12);
    while !app.quit && Instant::now() < until {
        match keys.try_recv() {
            Ok(e) => on_input(app, executor, e),
            Err(_) => break,
        }
    }
    true
}

/// An input event becomes a message with the time at which the input thread read it: the time
/// of its actions starts there (RESP-1, MSG-3).
fn on_input(app: &mut App, executor: &Executor, input: Input) {
    let msg = message(input.event, &mut shown().mouse);
    send_at(app, executor, msg, clock::at(input.read));
}

/// The message of an event of the terminal (MSG-1). A mouse event names the elements that the
/// last frame shows under the pointer (MOUSE-1).
pub fn message(event: Event, mouse: &mut crate::runtime::pointer::Mouse) -> Msg {
    match event {
        // A key that goes up ends `m` or `u` held in read mode (FILES-45, FILES-47).
        Event::Key(k) => Msg::Key(k),
        Event::Paste(s) => Msg::Paste(s),
        Event::Mouse(m) => mouse.message(m),
        Event::FocusGained => Msg::Focus(true),
        Event::FocusLost => Msg::Focus(false),
        Event::Resize(width, height) => Msg::Resize { width, height },
    }
}

/// A message of the runtime itself, with the time of now.
fn send(app: &mut App, executor: &Executor, msg: Msg) {
    send_at(app, executor, msg, clock::now());
}

/// A message with its time: each `update` of the loop goes through here, the one place that
/// measures it (BUDGET-2).
fn send_at(app: &mut App, executor: &Executor, msg: Msg, at: crate::core::app::At) {
    #[cfg(test)]
    let seen = scenario::recording().then(|| (format!("{msg:?}"), scenario::state_of(app)));
    let (kind, started) = (msg.kind(), crate::runtime::budget::start());
    let commands = of_core(crate::core::app::step::update(app, msg, at));
    #[cfg(test)]
    scenario::updated(app, seen, kind);
    executor.updated(kind, (started, crate::runtime::budget::end()));
    executor_run(executor, commands);
}

/// The commands that a step of the core returned, as they leave the core: a test records them
/// there, so that a command that the runtime adds after it is not one of the core (CORE-3).
fn of_core(commands: Vec<crate::core::app::Cmd>) -> Vec<crate::core::app::Cmd> {
    #[cfg(test)]
    scenario::asked(&commands);
    commands
}

/// The result of a step of the core and its commands, which `of_core` takes.
fn stepped<T>((value, commands): (T, Vec<crate::core::app::Cmd>)) -> (T, Vec<crate::core::app::Cmd>) {
    (value, of_core(commands))
}

/// The most results that the loop takes before it draws again.
const RESULTS_AT_ONCE: usize = 256;

/// The commands that the steps of the loop outside `update` left go to the executor. At a quit,
/// the exit of `runtime::exit` in its order: the writes of documents within the limit while the
/// screen draws, then the steps of the quit, then the rest of the commands in order (WRITE-7). A
/// write that fails keeps zendo open. True when the program ends; `given_up` gets what the exit
/// gave up, for the terminal after it (S76-5).
async fn leaves(screen: &mut Screen, app: &mut App, executor: &mut Executor, results: &mut mpsc::UnboundedReceiver<Msg>, (given_up, deadline): (&mut Option<String>, &mut Option<std::time::Instant>)) -> bool {
    executor_run(executor, of_core(crate::core::app::step::finish(app, crate::core::app::Commands::default())));
    let step = |app: &mut App, executor: &Executor, msg: Msg| send(app, executor, msg);
    let until = deadline.unwrap_or_else(|| std::time::Instant::now() + EXIT_LIMIT);
    let screen = std::cell::RefCell::new(screen);
    let settle = |app: &mut App, executor: &Executor| {
        let (quits, commands) = stepped(crate::core::app::step::run(app, crate::core::app::cli::settle_quit));
        executor_run(executor, commands);
        // The program ends: the last frame is written within the limit, and its write is in the
        // telemetry before the telemetry ends (FRAME-8).
        if quits {
            screen.borrow_mut().finish(app, executor, LAST_WRITE.min(until.saturating_duration_since(std::time::Instant::now())));
        }
        quits
    };
    let paint = |app: &mut App, executor: &Executor| drop(draw(&mut screen.borrow_mut(), app, executor, Redraw::Messages));
    match crate::runtime::exit::leaving(app, executor, results, (deadline, EXIT_LIMIT), (step, settle), paint).await {
        None | Some(crate::runtime::exit::Exit::Stays) => false,
        Some(crate::runtime::exit::Exit::Ends(why)) => {
            *given_up = why;
            true
        }
    }
}

#[cfg(test)]
#[path = "terminal_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "terminal_scenario_tests.rs"]
mod scenario;

#[cfg(test)]
#[path = "terminal_measure_tests.rs"]
mod measure;
