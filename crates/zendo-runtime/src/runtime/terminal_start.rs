//! The start of the loop of the terminal with the app: what the start of the program hands over,
//! the executor with its services, the first messages, and the facts of the machine that the
//! runtime reads once (PILLAR-12).
use crate::core::app;
use crate::core::app::Msg;
use crate::core::machine::version;
use crate::core::media::music as core_music;
use crate::core::screen::status;
use crate::core::screen::tips as core_tips;
use crate::core::shared::library_io;
use crate::runtime::Engine;
use crate::runtime::Executor;
use crate::runtime::docs::large_base;
use crate::runtime::perform::Context;
use crate::runtime::platform::event_loop::executor_run;
use crate::runtime::platform::program::Program;
use crate::runtime::sink::Sink;
use crate::setup::sync::Syncer;
use crate::text::editor::DateFormat;
use crate::{atomic, telemetry};
use std::env;
use std::mem;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::mpsc;
use tokio::sync::oneshot::Receiver;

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
pub(super) fn started(music: core_music::Output) -> Vec<Msg> {
    vec![
        Msg::sound(core_music::Msg::Start(music)),
        Msg::Tips(core_tips::Msg::Start),
    ]
}

/// The executor of the program with its services, and what the start hands over to it.
pub(super) fn begin(
    app: &Engine,
    start: &mut Start,
    results: mpsc::UnboundedSender<Msg>,
) -> Executor {
    begin_with(app, start, results, services)
}

/// The executor of the program, with the services on the disk.
fn services(app: &Engine, results: mpsc::UnboundedSender<Msg>) -> Executor {
    // The lock files of the documents are of the user: two zendo of two folders that write one
    // file wait for each other (WRITE-17).
    let mut context = Context::new(app.root().to_path_buf());
    context.locks = atomic::user_locks();
    // The lock of this zendo stays held while it runs, so that no other start takes its copies
    // of the bases for left ones; the copies that a crash left go, and a copy that cannot go now
    // goes at the next start: no file of the user depends on it (DOC-41).
    let (held, words) = large_base::start(&context.locks);
    held.into_iter().for_each(mem::forget);
    // A failure of the start of the copies shows once (FAIL-1).
    words
        .into_iter()
        .for_each(|words| drop(results.send(Msg::Status(status::Msg::Say(words)))));
    Executor::start(context, results)
}

/// The executor that `build` makes, and what the start of the program hands over to it: the
/// first commands of the core start, and the answer of the update check comes as a message. A
/// test gives its own `build`, with fake services, and runs the rest as the program does.
pub(super) fn begin_with(
    app: &Engine,
    start: &mut Start,
    results: mpsc::UnboundedSender<Msg>,
    build: fn(&Engine, mpsc::UnboundedSender<Msg>) -> Executor,
) -> Executor {
    let executor = build(app, results.clone());
    executor.set_version(start.version);
    if let Some(telemetry) = start.telemetry.take() {
        executor.set_telemetry(telemetry);
    }
    if let Some(update) = start.update.take() {
        tell_the_update(update, Sink::new(&results));
    }
    executor_run(app, &executor, mem::take(&mut start.first), Engine::ring);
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

/// What the notes sync wants the user to know comes to the library by itself when it changes
/// (NOTESREP-17, ASYNC-1, ADR 0043).
pub(super) fn tell_the_sync(start: &Start, sink: Sink<library_io::News>) {
    if let Some(syncer) = &start.syncer {
        syncer.tell(Box::new(move |label| {
            sink.send(library_io::News::Sync(label));
        }));
    }
}

/// A new identity of an app of this process, for `app::new::init`: no two apps get the same one.
/// The cache of the view is shared by the apps of a thread, and keeps the results of each apart
/// by it (VIEW-6).
pub fn app_identity() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// The facts of the machine that the core shows: the runtime reads them once, at the start. The
/// program adds the version of the help, which `setup::doctor` above the runtime makes, the fonts,
/// the message board and whether the actions are measured (`main`); with no version, the help
/// shows none. The keymap file is no fact of the machine:
/// `config::settings_of` reads it under the locks of the program, and `Driver::on_machine` under
/// those of its context (WRITE-17, A3R-100, A3R-110, A3R-120).
pub fn machine() -> app::Machine {
    app::Machine {
        dates: system_dates(),
        ..Default::default()
    }
}

/// The format of the dates of the locale of the system: the first of `LC_ALL`, `LC_TIME` and
/// `LANG` that is set and not empty (TEXT-15). The runtime reads the environment; `text` only
/// turns the name of the locale into a format (CORE-1).
pub fn system_dates() -> DateFormat {
    let var = ["LC_ALL", "LC_TIME", "LANG"]
        .into_iter()
        .filter_map(|v| env::var(v).ok())
        .find(|v| !v.is_empty());
    DateFormat::from_locale(&var.unwrap_or_default())
}
