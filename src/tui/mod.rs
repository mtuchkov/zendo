//! The terminal loop: input on its own thread, one draw for all waiting input, the output of the
//! Claude Code sessions, and the terminal modes.

mod caret;
mod sound;

use crate::app::{App, Msg};
use crate::runtime::perform::Context;
use crate::runtime::{Executor, clock};
use anyhow::Result;
use ratatui::crossterm::event::{self, DisableBracketedPaste, DisableFocusChange, DisableMouseCapture, EnableBracketedPaste, EnableFocusChange, EnableMouseCapture, Event};
use ratatui::crossterm::execute;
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

/// An agent process that runs when the loop starts: its handle and its events.
pub type Live = (crate::agent::AgentHandle, mpsc::UnboundedReceiver<crate::agent::Event>);

/// What the start of the program hands to the loop.
#[derive(Default)]
pub struct Start {
    /// The agent process that the start check left running.
    pub agent: Option<Live>,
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
    let mut tick = tokio::time::interval(Duration::from_millis(250));
    // While a button blinks: a frame each 100 ms, 20 shades in each period (ATTN-3).
    let mut pulse = tokio::time::interval(Duration::from_millis(100));
    pulse.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    // The lofi music opens its output here, not in App::new, so tests play nothing (LOFI-11).
    app.start_music(crate::music::Output::System);
    app.start_tips();
    let (results_tx, mut results) = mpsc::unbounded_channel();
    let mut executor = begin(app, start, results_tx);
    // What the notes sync wanted the user to know when the model heard of it last.
    let mut synced: Option<String> = None;
    // A service of the runtime has messages: the find panel has results (ADR 0017).
    let served = executor.wake();
    let printed = executor.printed();
    loop {
        term.draw(|f| app.draw(f, clock::now()))?;
        // The draw ended: the measurements of the actions take its time (RESP-1).
        send(app, &executor, Msg::Drawn);
        cursor_shape(app);
        // What the mouse left after the draw: text for the chat, or a copy for the clipboard;
        // the screen draws again with it.
        if app.pointer_done() {
            executor_run(&executor, app.take_out());
            continue;
        }
        if leaves(app, &mut executor, &mut results).await {
            return Ok(());
        }
        tokio::select! {
            Some(msg) = results.recv() => on_results(app, &executor, msg, &mut results),
            Some(e) = keys.recv() => on_inputs(app, &executor, e, keys),
            // A terminal printed: the model gets its screen.
            _ = printed.notified() => executor.screens().into_iter().for_each(|msg| send(app, &executor, msg)),
            _ = served.notified() => executor.service_messages().into_iter().for_each(|msg| send(app, &executor, msg)),
            _ = tick.tick() => {
                // The states of the terminals and of the notes sync come with the tick.
                let label = start.syncer.as_ref().map(|syncer| syncer.state().label());
                let sync = label.filter(|label| std::mem::replace(&mut synced, label.clone()) != *label).map(Msg::SyncLabel);
                executor.term_news().into_iter().chain(sync).chain([Msg::Tick]).for_each(|msg| send(app, &executor, msg));
            },
            // A drag at the edge of the transcript scrolls it (PANES-52).
            _ = pulse.tick(), if app.attention.blinking() || app.edge_drag().is_some() => send(app, &executor, Msg::Pulse),
        }
    }
}

/// One result, and what else is here, so that the text that the agent streams draws in one
/// frame.
fn on_results(app: &mut App, executor: &Executor, first: Msg, results: &mut mpsc::UnboundedReceiver<Msg>) {
    send(app, executor, first);
    for _ in 0..RESULTS_AT_ONCE {
        match results.try_recv() {
            Ok(msg) => send(app, executor, msg),
            Err(_) => break,
        }
    }
}

/// One input event, and the ones that are here within 12 ms: a trackpad sends a burst of scroll
/// events, and the screen draws once for them.
fn on_inputs(app: &mut App, executor: &Executor, first: Input, keys: &mut mpsc::UnboundedReceiver<Input>) {
    on_input(app, executor, first);
    let until = Instant::now() + Duration::from_millis(12);
    while !app.quit && app.pointer.clip().is_none() && Instant::now() < until {
        match keys.try_recv() {
            Ok(e) => on_input(app, executor, e),
            Err(_) => break,
        }
    }
}

/// The executor with its services, and what the start of the program hands over: the agent
/// process goes to its service, and the answer of the update check comes as a message.
fn begin(app: &App, start: &mut Start, results: mpsc::UnboundedSender<Msg>) -> Executor {
    let executor = Executor::start(Context::new(app.cfg.root.clone()), results.clone());
    if let Some((handle, events)) = start.agent.take() {
        executor.adopt_agent(handle, events);
    }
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
    executor
}

/// An input event becomes a message with the time at which the input thread read it: the time
/// of its actions starts there (RESP-1, MSG-3).
fn on_input(app: &mut App, executor: &Executor, input: Input) {
    let Some(msg) = message(input.event) else { return };
    executor_run(executor, app.update(msg, clock::at(input.read)));
}

/// The message of an event of the terminal; none for an event that zendo does not use.
pub fn message(event: Event) -> Option<Msg> {
    Some(match event {
        // A key that goes up ends `m` or `u` held in read mode (FILES-45, FILES-47).
        Event::Key(k) => Msg::Key(k),
        Event::Paste(s) => Msg::Paste(s),
        Event::Mouse(m) => Msg::Mouse(m),
        Event::FocusGained => Msg::Focus(true),
        Event::FocusLost => Msg::Focus(false),
        _ => return None,
    })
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
            other => executor.run(other),
        }
    }
}

/// Paste, mouse, and the kitty keyboard protocol where the terminal has it: then ctrl-i is not tab,
/// and shift-enter is not enter.
pub fn terminal_on() {
    use ratatui::crossterm::event::{KeyboardEnhancementFlags, PushKeyboardEnhancementFlags};
    let _ = execute!(std::io::stdout(), EnableBracketedPaste, EnableMouseCapture, EnableFocusChange);
    if ratatui::crossterm::terminal::supports_keyboard_enhancement().unwrap_or(false) {
        let _ = execute!(std::io::stdout(), PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES | KeyboardEnhancementFlags::REPORT_EVENT_TYPES));
        KITTY.store(true, std::sync::atomic::Ordering::Relaxed);
    }
}

pub fn terminal_off() {
    use ratatui::crossterm::cursor::SetCursorStyle;
    use ratatui::crossterm::event::PopKeyboardEnhancementFlags;
    if KITTY.swap(false, std::sync::atomic::Ordering::Relaxed) {
        let _ = execute!(std::io::stdout(), PopKeyboardEnhancementFlags);
    }
    let _ = execute!(std::io::stdout(), DisableBracketedPaste, DisableMouseCapture, DisableFocusChange, SetCursorStyle::DefaultUserShape, ratatui::crossterm::style::Print(caret::RESET_COLOR));
    *SHAPE.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

/// The terminal has the kitty keyboard protocol: ctrl-shift-s is not ctrl-s.
pub fn kitty() -> bool {
    KITTY.load(std::sync::atomic::Ordering::Relaxed)
}

static KITTY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static SHAPE: std::sync::Mutex<Option<caret::Caret>> = std::sync::Mutex::new(None);

/// The cursor: its shape and color for the pane with the keys and the float (FLOAT-16); written
/// only when it changes.
fn cursor_shape(app: &App) {
    use crate::keys::Pane;
    use std::io::Write;
    let read = app.key_pane() == Pane::Read && app.mode == crate::app::Mode::Read;
    let want = caret::look(read, app.writer.float().is_some());
    let mut last = SHAPE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if last.replace(want) != Some(want) {
        let mut out = std::io::stdout();
        let _ = out.write_all(caret::seq(want).as_bytes()).and_then(|()| out.flush());
    }
}
