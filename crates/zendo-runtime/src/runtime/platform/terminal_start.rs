//! The start of the loop of the terminal: the input thread, what the start of the program hands
//! over, the executor with its services, the writer of the frames, and the first facts of the
//! terminal.
use super::effects::run as executor_run;
use super::frame::Screen;
use super::send;
use crate::core::app;
use crate::core::app::Msg;
use crate::core::machine::version;
use crate::core::media::music as core_music;
use crate::core::screen::tips as core_tips;
use crate::core::shared::library_io;
use crate::runtime::perform::Context;
use crate::runtime::platform::program::{Program, Told};
use crate::runtime::platform::{Executor, frames};
use crate::runtime::sink::Sink;
use crate::setup::sync::Syncer;
use crate::{atomic, telemetry};
use ratatui::backend::Backend;
use ratatui::crossterm::event::{self, Event};
use ratatui::layout::Size;
use std::io::Write;
use std::time::{Duration, Instant};
use std::{mem, thread};
use tokio::sync::mpsc;
use tokio::sync::oneshot::Receiver;

/// An input event and the time when the input thread read it: the time of its actions starts
/// there, so the wait in the queue is in it (RESP-1).
pub struct Input {
    pub event: Event,
    pub read: Instant,
}

/// Terminal input runs on its own thread.
pub fn spawn_input(tx: mpsc::UnboundedSender<Input>) {
    thread::spawn(move || {
        loop {
            match event::poll(Duration::from_millis(100)) {
                Ok(true) => match event::read() {
                    Ok(event) => {
                        if tx
                            .send(Input {
                                event,
                                read: Instant::now(),
                            })
                            .is_err()
                        {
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
#[derive(smart_default::SmartDefault)]
pub struct Start {
    /// The first commands of the core, from `app::new::init`.
    pub first: Vec<app::Cmd>,
    /// The check for a newer zendo runs: its answer comes here.
    pub update: Option<Receiver<Option<String>>>,
    /// The log of the actions of the user, when the config has it on (TELEM-12).
    pub telemetry: Option<telemetry::Telemetry>,
    /// The version of zendo, which the root reads (ADR 0049); empty in a test of the loop.
    pub version: &'static str,
    /// What the exit gave up, for the terminal after it; the last sync of the notes does not run
    /// then, so that it commits no file halfway through a write (S76-5, S76-7).
    pub given_up: Option<String>,
    /// The sync of the notes repository; it stays here for its last run after the loop.
    pub syncer: Option<Syncer>,
    /// The audio output that the music of the loop opens: the one of the system. A test of the
    /// loop gives the output that plays nothing and opens at once, so that its start is the same
    /// on a machine with a sound server and on one with none (LOFI-3).
    #[default(core_music::Output::System)]
    pub music: core_music::Output,
}

/// The start plays the music (LOFI-11) and starts the tip menu, each with a message to `update`
/// once the executor ran the first commands of the core: the music opens its output `music` here,
/// not in `init`, so tests of the core play nothing (CORE-3).
pub(super) fn started<P: Program>(app: &mut P, executor: &Executor, music: core_music::Output) {
    send(app, executor, Msg::sound(core_music::Msg::Start(music)));
    send(app, executor, Msg::Tips(core_tips::Msg::Start));
}

/// The executor of the program with its services, and what the start hands over to it.
pub(super) fn begin<P: Program>(
    app: &P,
    start: &mut Start,
    results: mpsc::UnboundedSender<Msg>,
) -> Executor {
    begin_with(app, start, results, services::<P>)
}

/// The executor of the program, with the services on the disk.
fn services<P: Program>(app: &P, results: mpsc::UnboundedSender<Msg>) -> Executor {
    // The lock files of the documents are of the user: two zendo of two folders that write one
    // file wait for each other (WRITE-17).
    let mut context = Context::new(app.root().to_path_buf());
    context.locks = atomic::user_locks();
    Executor::start(context, results)
}

/// The executor that `build` makes, and what the start of the program hands over to it: the
/// first commands of the core start, and the answer of the update check comes as a message. A
/// test gives its own `build`, with fake services, and runs the rest as the program does.
pub(super) fn begin_with<P: Program>(
    app: &P,
    start: &mut Start,
    results: mpsc::UnboundedSender<Msg>,
    build: fn(&P, mpsc::UnboundedSender<Msg>) -> Executor,
) -> Executor {
    let executor = build(app, results.clone());
    executor.set_version(start.version);
    if let Some(telemetry) = start.telemetry.take() {
        executor.set_telemetry(telemetry);
    }
    if let Some(update) = start.update.take() {
        tell_the_update(update, Sink::new(&results));
    }
    executor_run(
        app,
        &executor,
        mem::take(&mut start.first),
        super::sound::ring,
    );
    executor
}

/// The answer of the check for a newer zendo comes to the check of the version by itself, when it
/// comes (ASYNC-1, ADR 0043).
pub(super) fn tell_the_update(update: Receiver<Option<String>>, sink: Sink<version::Msg>) {
    tokio::spawn(async move {
        if let Ok(found) = update.await {
            sink.send(version::Msg::Found(found));
        }
    });
}

/// The first size of the terminal, each later one comes as an event (LAYOUT-4); then its keyboard
/// protocol, so that the first fit has that size.
pub(super) fn told_the_terminal<P: Program>(app: &mut P, executor: &Executor, size: Option<Size>) {
    if let Some(size) = size {
        let resize = app.message(Told::Input(Event::Resize(size.width, size.height)));
        send(app, executor, resize);
    }
    let keyboard = app.message(Told::Keyboard {
        legacy: !super::kitty(),
    });
    send(app, executor, keyboard);
}

/// The writer of the frames takes over the terminal, and the bytes of the loop go to it; the
/// frames that it wrote come back through the receiver (FRAME-1, FRAME-6).
pub(super) fn open_screen<B, H>(
    (term, out, hold): (
        ratatui::Terminal<B>,
        impl Write + Send + 'static,
        frames::Hold,
    ),
) -> Screen<H>
where
    B: Backend + Send + 'static,
    B::Error: 'static,
{
    let screen = Screen::new(term, out, hold);
    super::effects::send_to(screen.bytes());
    screen
}

/// What the notes sync wants the user to know comes to the library by itself when it changes
/// (NOTESREP-17, ASYNC-1, ADR 0043).
pub(super) fn tell_the_sync(start: &Start, sink: Sink<library_io::News>) {
    if let Some(syncer) = &start.syncer {
        syncer.tell(Box::new(move |label| {
            sink.send(library_io::News::Sync(label));
        }));
    }
}
