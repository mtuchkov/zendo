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

pub use modes::{kitty, terminal_off, terminal_on};
pub use panic::Restore;
use effects::run as executor_run;
use frame::{Redraw, Screen, Writes, draw, shown, written};

use crate::core::app::{App, Msg};
use crate::runtime::perform::Context;
use crate::runtime::{EXIT_LIMIT, Executor, clock};
use anyhow::Result;
use ratatui::crossterm::event::{self, Event};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// An input event and the time when the input thread read it: the time of its actions starts
/// there, so the wait in the queue is in it (RESP-1).
pub struct Input {
    pub event: Event,
    pub read: Instant,
}

/// Terminal input runs on its own thread.
pub fn spawn_input(tx: mpsc::UnboundedSender<Input>) {
    std::thread::spawn(move || {
        loop {
            match event::poll(Duration::from_millis(100)) {
                Ok(true) => match event::read() {
                    Ok(event) => {
                        if tx.send(Input { event, read: Instant::now() }).is_err() {
                            return;
                        }
                    }
                    Err(_) => return,
                },
                Ok(false) => {}
                Err(_) => return,
            }
        }
    });
}

/// What the start of the program hands to the loop.
#[derive(Default)]
pub struct Start {
    /// The first commands of the core, from `app::new::init`.
    pub first: Vec<crate::core::app::Cmd>,
    /// The check for a newer zendo runs: its answer comes here.
    pub update: Option<tokio::sync::oneshot::Receiver<Option<String>>>,
    /// The log of the actions of the user, when the config has it on (TELEM-12).
    pub telemetry: Option<crate::telemetry::Telemetry>,
    /// What the exit gave up, for the terminal after it; the last sync of the notes does not run
    /// then, so that it commits no file halfway through a write (S76-5, S76-7).
    pub given_up: Option<String>,
    /// The sync of the notes repository; it stays here for its last run after the loop.
    pub syncer: Option<crate::setup::sync::Syncer>,
}

/// The loop of the program on the terminal `term`, which a writer of the frames takes over
/// (FRAME-1).
pub async fn run(term: ratatui::DefaultTerminal, app: &mut App, keys: &mut mpsc::UnboundedReceiver<Input>, start: &mut Start) -> Result<()> {
    // The services of the runtime are asked for their news this often; the core hears of a
    // change only (SUB-3).
    let mut poll = tokio::time::interval(POLL);
    poll.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    start.first.extend(started(app));
    let (results_tx, mut results) = mpsc::unbounded_channel();
    let size = term.size().ok();
    let (mut screen, mut written_frames) = open_screen(term);
    let mut executor = begin(app, start, results_tx);
    told_the_terminal(app, &executor, size);
    // The writes of the frames that the loop heard of (FRAME-8).
    let mut writes = Writes::default();
    // What the notes sync wanted the user to know when the model heard of it last.
    let mut synced: Option<String> = None;
    // A service of the runtime has messages: the find panel has results (ADR 0017).
    let served = executor.wake();
    let printed = executor.printed();
    // The screen draws after a message, and when the view asked for one more frame (ASYNC-2).
    let (mut dirty, mut frame_at, mut ticked) = (true, None, tokio::time::Instant::now());
    // The next draw is only one more frame of an animation: no message came (VIEW-10).
    let mut animates = false;
    // A terminal printed: its screen comes to the model at this time, at most each `SCREEN_GAP`.
    let (mut screens_at, mut screened) = (None, ticked);
    // The end of the time limit of a quit that runs (WRITE-7, S76-2).
    let mut exit_deadline = None;
    loop {
        if std::mem::take(&mut dirty) {
            let why = if std::mem::take(&mut animates) { Redraw::Frame } else { Redraw::Messages };
            crate::runtime::exit::way_out(draw(&mut screen, app, &executor, why), app, &mut executor, &mut start.given_up)?;
            frame_at = crate::core::app::wake::frame_wait(app).map(|wait| tokio::time::Instant::now() + wait);
        }
        if leaves(&mut screen, app, &mut executor, &mut results, (&mut start.given_up, &mut exit_deadline)).await {
            return Ok(());
        }
        if dirty {
            continue;
        }
        // The sources follow the subscriptions of the model as it is now (SUB-2).
        executor.subscribe(&crate::core::app::sub::subscriptions(app));
        // The time of the next timed change of the model; two timer messages are never closer
        // than `TIMER_GAP`.
        let wake = crate::core::app::wake::next_wake(app).map(|at| tokio::time::Instant::from_std(at).max(ticked + TIMER_GAP));
        tokio::select! {
            Some(msg) = results.recv() => dirty = on_results(app, &executor, msg, &mut results),
            // The writer wrote a frame: no new frame for it (FRAME-6, FRAME-7).
            Some(frame) = written_frames.recv() => written(app, &executor, &mut writes, frame),
            Some(e) = keys.recv() => dirty = on_inputs(app, &executor, e, keys),
            // A terminal printed: the model gets its screen, one snapshot for a burst of output,
            // so that a program that floods its terminal does not hold the keys (ASYNC-2).
            _ = printed.notified(), if screens_at.is_none() => screens_at = Some((screened + SCREEN_GAP).max(tokio::time::Instant::now())),
            _ = tokio::time::sleep_until(screens_at.unwrap_or(ticked)), if screens_at.is_some() => {
                (screens_at, screened) = (None, tokio::time::Instant::now());
                dirty = send_all(app, &executor, executor.screens());
            },
            _ = served.notified() => dirty = send_all(app, &executor, executor.service_messages()),
            _ = poll.tick() => dirty = send_all(app, &executor, runtime_news(&executor, start, &mut synced)),
            // The model waits for this time: one timer message (VIEW-11, KEYMAP-9).
            _ = tokio::time::sleep_until(wake.unwrap_or(ticked)), if wake.is_some() => {
                ticked = tokio::time::Instant::now();
                dirty = send_all(app, &executor, [Msg::Tick]);
            },
            // Something on the screen moves with the time: one more frame, with no message
            // (VIEW-9, SUB-9).
            _ = tokio::time::sleep_until(frame_at.unwrap_or(ticked)), if frame_at.is_some() => (dirty, animates) = (true, true),
        }
    }
}

/// The least time between two snapshots of the screens of the terminals.
const SCREEN_GAP: Duration = Duration::from_millis(30);
/// The runtime asks its services for news this often.
const POLL: Duration = Duration::from_millis(250);
/// The first size of the terminal, each later one comes as an event (LAYOUT-4); then its keyboard
/// protocol, so that the first fit has that size.
fn told_the_terminal(app: &mut App, executor: &Executor, size: Option<ratatui::layout::Size>) {
    if let Some(size) = size {
        send(app, executor, Msg::Resize { width: size.width, height: size.height });
    }
    send(app, executor, Msg::Keyboard { legacy: !kitty() });
}

/// The writer of the frames takes over the terminal, and the bytes of the loop go to it; the
/// frames that it wrote come back through the receiver (FRAME-1, FRAME-6).
fn open_screen(term: ratatui::DefaultTerminal) -> (Screen, mpsc::UnboundedReceiver<crate::runtime::frames::Written>) {
    let (wrote, written) = mpsc::unbounded_channel();
    let screen = Screen::new(term, std::io::stdout(), move |frame| {
        let _ = wrote.send(frame);
    });
    effects::send_to(screen.bytes());
    (screen, written)
}

/// The least time between two timer messages: a deadline that the core does not move cannot
/// make the loop spin.
const TIMER_GAP: Duration = Duration::from_millis(20);

/// The news of the services that the loop asks: the states of the terminals, and what the notes
/// sync wants the user to know when it changed.
fn runtime_news(executor: &Executor, start: &Start, synced: &mut Option<String>) -> Vec<Msg> {
    let label = start.syncer.as_ref().map(|syncer| syncer.state().label());
    let sync = label.filter(|label| std::mem::replace(synced, label.clone()) != *label).map(Msg::SyncLabel);
    executor.term_news().into_iter().chain(sync).collect()
}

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

/// The lofi music opens its output here, not in `init`, so tests play nothing (LOFI-11), and the
/// tip menu starts: their commands go after the first commands of the core.
fn started(app: &mut App) -> Vec<crate::core::app::Cmd> {
    let ((), commands) = crate::core::app::step::run(app, |app, cmds| {
        crate::core::app::music::music_msg(app, cmds, crate::core::music::Msg::Start(crate::music::Output::System));
        crate::core::app::tips::tips_msg(app, cmds, crate::core::tips::Msg::Start);
    });
    commands
}

/// The executor with its services, and what the start of the program hands over: the first
/// commands of the core start, and the answer of the update check comes as a message.
fn begin(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    // The lock files of the documents are of the user: two zendo of two folders that write one
    // file wait for each other (WRITE-17).
    let mut context = Context::new(app.cfg.root.clone());
    context.locks = crate::atomic::user_locks();
    let executor = Executor::start(context, results.clone());
    if let Some(telemetry) = start.telemetry.take() {
        executor.set_telemetry(telemetry);
    }
    if let Some(update) = start.update.take() {
        tokio::spawn(async move {
            if let Ok(found) = update.await {
                let _ = results.send(Msg::UpdateFound(found));
            }
        });
    }
    executor_run(&executor, std::mem::take(&mut start.first));
    executor
}

/// An input event becomes a message with the time at which the input thread read it: the time
/// of its actions starts there (RESP-1, MSG-3).
fn on_input(app: &mut App, executor: &Executor, input: Input) {
    let msg = message(input.event, &mut shown().mouse);
    executor_run(executor, crate::core::app::step::update(app, msg, clock::at(input.read)));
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
    executor_run(executor, crate::core::app::step::update(app, msg, clock::now()));
}

/// The most results that the loop takes before it draws again.
const RESULTS_AT_ONCE: usize = 256;

/// The commands that the steps of the loop outside `update` left go to the executor. At a quit,
/// the exit of `runtime::exit` in its order: the writes of documents within the limit while the
/// screen draws, then the steps of the quit, then the rest of the commands in order (WRITE-7). A
/// write that fails keeps zendo open. True when the program ends; `given_up` gets what the exit
/// gave up, for the terminal after it (S76-5).
async fn leaves(screen: &mut Screen, app: &mut App, executor: &mut Executor, results: &mut mpsc::UnboundedReceiver<Msg>, (given_up, deadline): (&mut Option<String>, &mut Option<std::time::Instant>)) -> bool {
    executor_run(executor, crate::core::app::step::finish(app, crate::core::app::Commands::default()));
    let step = |app: &mut App, executor: &Executor, msg: Msg| send(app, executor, msg);
    let settle = |app: &mut App, executor: &Executor| {
        let (quits, commands) = crate::core::app::step::run(app, crate::core::app::cli::settle_quit);
        executor_run(executor, commands);
        quits
    };
    let paint = |app: &mut App, executor: &Executor| drop(draw(screen, app, executor, Redraw::Messages));
    match crate::runtime::exit::leaving(app, executor, results, (deadline, EXIT_LIMIT), (step, settle), paint).await {
        None | Some(crate::runtime::exit::Exit::Stays) => false,
        Some(crate::runtime::exit::Exit::Ends(why)) => {
            *given_up = why;
            true
        }
    }
}
