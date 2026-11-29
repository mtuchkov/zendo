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

/// What the mouse left after the draw: text for the chat, or a copy for the clipboard. True when
/// there was some, so that the screen draws again.
fn take_pointer(app: &mut App) -> bool {
    if let Some(text) = app.pointer.take_to_chat() {
        app.mouse_to_chat(text);
        return true;
    }
    let Some(text) = app.pointer.take_clip() else { return false };
    crate::text::select::copy(&text);
    app.pointer.copied(text.clone());
    let n = text.chars().count();
    app.flash(format!("copied {n} character{}", if n == 1 { "" } else { "s" }));
    true
}

/// An agent process that runs when the loop starts: its handle and its events.
pub type Live = (crate::agent::AgentHandle, mpsc::UnboundedReceiver<crate::agent::Event>);

pub async fn run(
    term: &mut ratatui::DefaultTerminal,
    app: &mut App,
    keys: &mut mpsc::UnboundedReceiver<Input>,
    live: Option<Live>,
) -> Result<()> {
    let mut tick = tokio::time::interval(Duration::from_millis(250));
    // While a button blinks: a frame each 100 ms, 20 shades in each period (ATTN-3).
    let mut pulse = tokio::time::interval(Duration::from_millis(100));
    pulse.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    // The lofi music opens its output here, not in App::new, so tests play nothing (LOFI-11).
    app.start_music(crate::music::Output::System);
    app.start_tips();
    let (results_tx, mut results) = mpsc::unbounded_channel();
    let mut executor = Executor::start(Context::new(app.cfg.root.clone()), results_tx);
    // A service of the runtime has messages: the find panel has results (ADR 0017).
    let served = executor.wake();
    let printed = executor.printed();
    if let Some((handle, events)) = live {
        executor.adopt_agent(handle, events);
    }
    loop {
        term.draw(|f| app.draw(f, clock::now()))?;
        app.drawn_at(Instant::now());
        cursor_shape(app);
        if std::mem::take(&mut app.attention.bells) > 0 {
            sound::ring();
        }
        if take_pointer(app) {
            continue;
        }
        if leaves(app, &mut executor, &mut results).await {
            return Ok(());
        }
        tokio::select! {
            Some(msg) = results.recv() => {
                send(app, &executor, msg);
                // Take what else is here, so that the text that the agent streams draws in one
                // frame.
                for _ in 0..RESULTS_AT_ONCE {
                    match results.try_recv() {
                        Ok(msg) => send(app, &executor, msg),
                        Err(_) => break,
                    }
                }
            },
            Some(e) = keys.recv() => {
                on_input(app, &executor, e);
                // A trackpad sends a burst of scroll events: take all that are here, then draw once.
                let until = Instant::now() + Duration::from_millis(12);
                while !app.quit && app.pointer.clip().is_none() && Instant::now() < until {
                    match keys.try_recv() {
                        Ok(e) => on_input(app, &executor, e),
                        Err(_) => break,
                    }
                }
            },
            // A terminal printed: the model gets its screen.
            _ = printed.notified() => executor.screens().into_iter().for_each(|msg| send(app, &executor, msg)),
            _ = served.notified() => executor.service_messages().into_iter().for_each(|msg| send(app, &executor, msg)),
            _ = tick.tick() => {
                // The states of the terminals come with the tick.
                executor.term_news().into_iter().for_each(|msg| send(app, &executor, msg));
                send(app, &executor, Msg::Tick);
            },
            // A drag at the edge of the transcript scrolls it (PANES-52).
            _ = pulse.tick(), if app.attention.blinking() || app.edge_drag().is_some() => send(app, &executor, Msg::Pulse),
        }
    }
}

/// An input event becomes a message with the time at which the input thread read it: the time
/// of its actions starts there (RESP-1, MSG-3).
fn on_input(app: &mut App, executor: &Executor, input: Input) {
    app.input_at(input.read);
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
    commands.into_iter().for_each(|command| executor.run(command));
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
