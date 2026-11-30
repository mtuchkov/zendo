//! The terminal loop: input on its own thread, one draw for all waiting input, the output of the
//! Claude Code sessions, and the terminal modes.

mod caret;
mod modes;
mod sound;

pub use modes::{kitty, terminal_off, terminal_on};
use modes::cursor_shape;

use crate::app::{App, Msg};
use crate::runtime::perform::Context;
use crate::runtime::{Executor, clock};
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

/// Ring the bell of the terminal.
pub fn ring() {
    sound::ring();
}

/// What the start of the program hands to the loop.
#[derive(Default)]
pub struct Start {
    /// The first commands of the core, from `App::init`.
    pub first: Vec<crate::app::Cmd>,
    /// The check for a newer zendo runs: its answer comes here.
    pub update: Option<tokio::sync::oneshot::Receiver<Option<String>>>,
    /// The log of the actions of the user, when the config has it on (TELEM-12).
    pub telemetry: Option<crate::telemetry::Telemetry>,
    /// The sync of the notes repository; it stays here for its last run after the loop.
    pub syncer: Option<crate::setup::sync::Syncer>,
}

pub async fn run(
    term: &mut ratatui::DefaultTerminal,
    app: &mut App,
    keys: &mut mpsc::UnboundedReceiver<Input>,
    start: &mut Start,
) -> Result<()> {
    // The services of the runtime are asked for their news this often; the core hears of a
    // change only (SUB-3).
    let mut poll = tokio::time::interval(POLL);
    poll.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    // The lofi music opens its output here, not in `init`, so tests play nothing (LOFI-11).
    app.start_music(crate::music::Output::System);
    app.start_tips();
    let (results_tx, mut results) = mpsc::unbounded_channel();
    let mut executor = begin(app, start, results_tx);
    // The first size of the terminal; each later one comes as an event (LAYOUT-4).
    if let Ok(size) = term.size() {
        send(app, &executor, Msg::Resize { width: size.width, height: size.height });
    }
    // What the notes sync wanted the user to know when the model heard of it last.
    let mut synced: Option<String> = None;
    // A service of the runtime has messages: the find panel has results (ADR 0017).
    let served = executor.wake();
    let printed = executor.printed();
    // The screen draws after a message, and when the view asked for one more frame (ASYNC-2).
    let (mut dirty, mut frame_at, mut ticked) = (true, None, tokio::time::Instant::now());
    // A terminal printed: its screen comes to the model at this time, at most each `SCREEN_GAP`.
    let (mut screens_at, mut screened) = (None, ticked);
    loop {
        if std::mem::take(&mut dirty) {
            draw(term, app, &executor)?;
            frame_at = app.frame_wait().map(|wait| tokio::time::Instant::now() + wait);
        }
        if leaves(app, &mut executor, &mut results).await {
            return Ok(());
        }
        if dirty {
            continue;
        }
        // The sources follow the subscriptions of the model as it is now (SUB-2).
        executor.subscribe(&app.subscriptions());
        // The time of the next timed change of the model; two timer messages are never closer
        // than `TIMER_GAP`.
        let wake = app.next_wake().map(|at| tokio::time::Instant::from_std(at).max(ticked + TIMER_GAP));
        tokio::select! {
            Some(msg) = results.recv() => dirty = on_results(app, &executor, msg, &mut results),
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
            _ = tokio::time::sleep_until(frame_at.unwrap_or(ticked)), if frame_at.is_some() => dirty = true,
        }
    }
}

/// The least time between two snapshots of the screens of the terminals.
const SCREEN_GAP: Duration = Duration::from_millis(30);
/// The runtime asks its services for news this often.
const POLL: Duration = Duration::from_millis(250);
/// The least time between two timer messages: a deadline that the core does not move cannot
/// make the loop spin.
const TIMER_GAP: Duration = Duration::from_millis(20);

/// One frame. The loop keeps its cells: the text of a mouse selection is read from them.
fn draw(term: &mut ratatui::DefaultTerminal, app: &mut App, executor: &Executor) -> Result<()> {
    // The frame has the size of the terminal as it is now: the model hears of a new size
    // before the draw, so that the layout of the model is the layout of the frame (LAYOUT-4).
    if let Some(size) = term.size().ok().filter(|size| *size != app.screen) {
        send(app, executor, Msg::Resize { width: size.width, height: size.height });
    }
    let mut hits = Vec::new();
    let frame = term.draw(|f| hits = app.draw(f, clock::now()))?.buffer.clone();
    let mut shown = shown();
    shown.frame = Some(frame);
    shown.mouse.show(hits);
    drop(shown);
    // The draw ended: the measurements of the actions take its time (RESP-1).
    send(app, executor, Msg::Drawn);
    cursor_shape(app);
    Ok(())
}

/// What the terminal shows: the cells of the last frame, and its elements for the mouse.
#[derive(Default)]
struct Shown {
    frame: Option<ratatui::buffer::Buffer>,
    mouse: crate::runtime::pointer::Mouse,
}

/// The last frame that the loop drew.
fn shown() -> std::sync::MutexGuard<'static, Shown> {
    static SHOWN: std::sync::LazyLock<std::sync::Mutex<Shown>> = std::sync::LazyLock::new(Default::default);
    SHOWN.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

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

/// The executor with its services, and what the start of the program hands over: the first
/// commands of the core start, and the answer of the update check comes as a message.
fn begin(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = Executor::start(Context::new(app.cfg.root.clone()), results.clone());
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
    executor_run(executor, app.update(msg, clock::at(input.read)));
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
    executor_run(executor, app.update(msg, clock::now()));
}

/// The most results that the loop takes before it draws again.
const RESULTS_AT_ONCE: usize = 256;

/// The time that the exit gives to the writes that wait (WRITE-7).
const EXIT_LIMIT: Duration = Duration::from_secs(2);

/// The commands that the steps of the loop outside `update` left go to the executor. At the
/// exit, the loop takes the answers of the writes of documents until none waits, within the
/// limit, and the commands in order are done before the loop ends (WRITE-7).
async fn leaves(app: &mut App, executor: &mut Executor, results: &mut mpsc::UnboundedReceiver<Msg>) -> bool {
    executor_run(executor, app.take_out());
    if !(app.quit && app.settle_quit()) {
        return false;
    }
    executor_run(executor, app.take_out());
    let limit = tokio::time::Instant::now() + EXIT_LIMIT;
    while !app.writes_done() {
        match tokio::time::timeout_at(limit, results.recv()).await {
            Ok(Some(msg)) => send(app, executor, msg),
            _ => break,
        }
    }
    executor.finish();
    true
}

/// The commands of one message go to the executor, and the loop goes on (COMMAND-6, ASYNC-1).
fn executor_run(executor: &Executor, commands: Vec<crate::app::Cmd>) {
    use std::io::Write;
    for command in commands {
        match command {
            // An escape sequence goes to the terminal here, between two frames.
            crate::app::Cmd::Escape(text) => {
                let mut out = std::io::stdout();
                let _ = out.write_all(text.as_bytes()).and_then(|()| out.flush());
            }
            // The text of a mouse selection is in the cells of the last frame (MOUSE-2).
            crate::app::Cmd::ReadScreen(selection) => {
                let shown = shown();
                executor.tell(crate::runtime::pointer::screen_text(shown.frame.as_ref(), &shown.mouse, &selection));
            }
            other => executor.run(other),
        }
    }
}
