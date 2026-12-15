//! The UI loop (chapter 11 of the zendo book). It waits only for a message or a timer, applies
//! all the messages that are ready, gives the commands to the executor, and draws one time
//! (ASYNC-1, ASYNC-2, ASYNC-8). It never waits for a command.

use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use super::budget::Cycle;
use super::disk::Disk;
use super::executor::Executor;
use super::frames::Screen;
use super::hit_map::HitMap;
use super::saver::Saver;
use super::sources::Sources;
use super::telemetry::Telemetry;
use super::watch::Watch;
use super::{Event, Input};
use crate::tea_demo::core::{self, Cmd, Model, Msg};
use std::iter;
use tokio::time;

const DEBOUNCE: Duration = Duration::from_millis(300);
/// How long the exit waits for the writes (WRITE-7).
const EXIT_LIMIT: Duration = Duration::from_secs(2);

pub struct Services {
    pub disk: Arc<dyn Disk>,
    pub seed_delay: Duration,
    pub telemetry: Telemetry,
    /// The watch of the state file; a test that watches nothing gives none.
    pub watch: Option<Arc<dyn Watch>>,
}

pub async fn run_loop(
    model: Model,
    cmds: Vec<Cmd>,
    events: &mut UnboundedReceiver<Event>,
    sender: UnboundedSender<Event>,
    services: Services,
    screen: &mut impl Screen,
) -> Model {
    let mut runtime = Runtime::new(model, sender, services, screen);
    runtime.dispatch(cmds);
    runtime.settle(Instant::now());
    runtime.draw(Cycle::start());
    loop {
        let first = match runtime.wake() {
            Some(at) => time::timeout_at(at.into(), events.recv())
                .await
                .ok()
                .flatten(),
            None => events.recv().await,
        };
        let mut cycle = Cycle::start();
        for event in first
            .into_iter()
            .chain(iter::from_fn(|| events.try_recv().ok()))
        {
            runtime.apply(event, &mut cycle);
        }
        let now = Instant::now();
        runtime.settle(now);
        if runtime.is_done(now) {
            return runtime.model;
        }
        runtime.draw(cycle);
    }
}

struct Runtime<'s, S> {
    model: Model,
    executor: Executor,
    saver: Saver,
    hits: HitMap,
    sources: Sources,
    telemetry: Telemetry,
    screen: &'s mut S,
    quit_by: Option<Instant>,
}

impl<'s, S: Screen> Runtime<'s, S> {
    fn new(
        model: Model,
        sender: UnboundedSender<Event>,
        services: Services,
        screen: &'s mut S,
    ) -> Self {
        Self {
            model,
            executor: Executor::new(services.disk, services.seed_delay, sender.clone()),
            saver: Saver::new(DEBOUNCE),
            hits: HitMap::default(),
            sources: Sources::new(sender, services.watch),
            telemetry: services.telemetry,
            screen,
            quit_by: None,
        }
    }

    fn apply(&mut self, event: Event, cycle: &mut Cycle) {
        let msg = match event {
            Event::Input(Input::Key(key)) => Some(Msg::Key(key)),
            Event::Input(Input::Click(at)) => self.hits.click(at),
            Event::Input(Input::Resize(size)) => Some(Msg::Resize(size)),
            Event::Msg(msg) => Some(msg),
            Event::Saved(msg) => {
                self.saver.done();
                Some(msg)
            }
        };
        let Some(msg) = msg else { return };
        let kind = msg.kind();
        let started = Instant::now();
        let cmds = core::update(&mut self.model, msg);
        cycle.update(kind, started.elapsed(), &self.telemetry);
        self.dispatch(cmds);
    }

    /// The answer to a command of a component is a message of that component, in the wrapper
    /// of the command (COMP-6).
    fn dispatch(&mut self, cmds: Vec<Cmd>) {
        for cmd in cmds {
            match cmd {
                Cmd::Board(cmd) => self.executor.board(cmd, Msg::Board),
                Cmd::Store(cmd) => self.executor.store(cmd, Msg::Store),
                Cmd::Status(cmd) => self.executor.status(cmd, Msg::Status),
                Cmd::Quit => {
                    let now = Instant::now();
                    self.quit_by.get_or_insert(now + EXIT_LIMIT);
                    self.saver.hurry(now);
                }
            }
        }
    }

    /// After the messages of a cycle: the sources that the core asks for (SUB-2), and the write
    /// of the saved state when it is due (WRITE-9).
    fn settle(&mut self, now: Instant) {
        self.sources.sync(&core::subscriptions(&self.model));
        let unsaved = core::unsaved(&self.model);
        self.saver
            .note(unsaved.as_ref().map(|unsaved| unsaved.version), now);
        if let Some(unsaved) = unsaved
            && self.saver.start(now)
        {
            self.executor.save(unsaved.save());
        }
    }

    fn draw(&mut self, cycle: Cycle) {
        let started = Instant::now();
        let ui = core::view(&self.model);
        self.hits = HitMap::new(ui.buffer.area, ui.hits);
        let view = started.elapsed();
        self.screen.show(ui.buffer);
        cycle.finish(view, &self.telemetry);
    }

    fn wake(&self) -> Option<Instant> {
        [self.saver.wake(), self.quit_by]
            .into_iter()
            .flatten()
            .min()
    }

    /// The exit waits for the writes, up to its limit (WRITE-7): the saved state, and a choice
    /// in a conflict. A write that is still running then keeps its backup on the disk (FAIL-7).
    fn is_done(&self, now: Instant) -> bool {
        let written = self.saver.is_idle() && !self.executor.is_writing();
        self.quit_by.is_some_and(|by| written || now >= by)
    }
}

#[cfg(test)]
#[path = "run_loop_tests.rs"]
mod tests;
