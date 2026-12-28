//! The router of the app as the executor of the platform knows it: the commands, the messages and
//! the subscriptions of the core, with what the executor does with each command (PILLAR-12,
//! PILLAR-18). The keys of the router (`perform::keys`) and the services do the work.
use crate::core::app::{Cmd, FileOp, Msg, SafeCmd, Sub, Task, Ticket};
use crate::core::shared::writes_io;
use crate::runtime::perform::{self, Context, keys};
use crate::runtime::platform;
use crate::runtime::platform::gate::Gate;
use crate::runtime::platform::route::{Route, Serve};
use crate::runtime::platform::sources::{Asked, Sources};
use crate::runtime::platform::writer::{self, Writer};
use crate::runtime::services::Services;
use crate::runtime::sink::Sink;
use crate::runtime::starter;
use crate::telemetry::Telemetry;
use crate::text::decor::Highlight;
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Notify;
use tokio::sync::mpsc::UnboundedSender;

/// The router of the commands of the app.
pub struct Router;

/// The executor of the commands of the app.
pub type Executor = platform::Executor<Router>;

impl Route for Router {
    type Cmd = Cmd;
    type Msg = Msg;
    type Sub = Sub;
    type Context = Context;
    type Key = (Task, Ticket);
    type Services = Services;

    const WRITES: writer::Keys<Self> = keys::WRITES;

    fn perform(command: Cmd, context: &Context) -> Vec<Msg> {
        perform::perform(command, context)
    }

    fn cancel(command: &Cmd) -> Option<(Task, Ticket)> {
        match command {
            Cmd::Safe(SafeCmd::Cancel(task, ticket)) => Some((*task, *ticket)),
            _ => None,
        }
    }

    fn key(command: &Cmd) -> Option<(Task, Ticket)> {
        command.task()
    }

    fn in_order(command: &Cmd) -> bool {
        command.in_order()
    }

    fn change(command: &Cmd) -> Option<&'static str> {
        keys::change_of(command)
    }

    fn awaited(command: &Cmd) -> bool {
        keys::awaited(command)
    }

    fn write_of(command: &Cmd) -> Option<&PathBuf> {
        keys::write_of(command)
    }

    fn unsent_of(command: &Cmd) -> Option<&PathBuf> {
        keys::unsent_of(command)
    }

    fn of_files(command: &Cmd) -> bool {
        keys::write_of(command).is_some()
            || matches!(
                command,
                Cmd::Safe(SafeCmd::NoteFollowed { .. }) | Cmd::File(FileOp::Move { .. })
            )
    }

    fn to_gate(command: &Cmd) -> bool {
        keys::to_gate(command)
    }

    fn gate(writer: Writer<Self>, wake: Arc<Notify>) -> Box<dyn Gate<Self> + Send> {
        keys::gate(writer, wake)
    }

    fn to_sources(command: Cmd) -> ControlFlow<Asked, Cmd> {
        keys::to_sources(command)
    }

    /// The asks of a highlight start a run for each one that has no parse and whose window the
    /// cache has not; the others need none (DOC-3, TICKET-10).
    fn spread(command: Cmd, context: &Context) -> ControlFlow<Vec<Cmd>, Cmd> {
        match command {
            Cmd::Highlight(highlight) if !matches!(*highlight, Highlight::Run(..)) => {
                let runs = context.decor.lock().unwrap().begin(&highlight);
                ControlFlow::Break(
                    runs.into_iter()
                        .map(|(id, ask)| Cmd::Highlight(Box::new(Highlight::Run(id, ask))))
                        .collect(),
                )
            }
            other => ControlFlow::Continue(other),
        }
    }

    fn kind(msg: &Msg) -> &'static str {
        msg.kind()
    }

    fn told(results: &UnboundedSender<Msg>) -> Box<dyn writer::Told<Msg>> {
        Box::new(Sink::<writes_io::News>::new(results))
    }

    fn services(results: UnboundedSender<Msg>, context: &Context) -> Services {
        let mut services = Services::new(results, context.locks.clone());
        services.copying.tools = context.copy_tools;
        services
    }

    fn sources(results: UnboundedSender<Msg>) -> Sources<Sub> {
        starter::sources(results)
    }

    fn subscribe(sources: &mut Sources<Sub>, services: &mut Services, wanted: &[Sub]) {
        sources.sync(wanted, services);
        services.servers(wanted);
    }
}

/// The services of the app, as the executor uses them: the news of a service is wrapped once
/// into the message of the root (COMP-6, ADR 0043).
impl Serve<Router> for Services {
    type Telemetry = Telemetry;

    fn take(&mut self, command: Cmd) -> Option<Cmd> {
        Services::take(self, command)
    }

    fn wake(&self) -> Arc<Notify> {
        Services::wake(self)
    }

    fn printed(&self) -> Arc<Notify> {
        Services::printed(self)
    }

    fn screens(&mut self) -> Option<Msg> {
        Services::screens(self).map(Msg::agent)
    }

    fn poll(&mut self) -> Vec<Msg> {
        let (found, terms) = Services::poll(self);
        let found = found.into_iter().map(Msg::docs);
        found.chain(terms.map(Msg::agent)).collect()
    }

    fn tick(&mut self, now: Instant) {
        Services::tick(self, now);
    }

    fn due(&mut self) -> Option<Instant> {
        self.telemetry.due()
    }

    fn measure(&mut self, record: serde_json::Value) {
        self.telemetry.measure(record);
    }

    fn set_telemetry(&mut self, telemetry: Telemetry) {
        self.telemetry = telemetry;
    }

    fn set_version(&mut self, version: &'static str) {
        Services::set_version(self, version);
    }

    fn finish(&mut self, until: Instant) -> Option<&'static str> {
        Services::finish(self, until)
    }

    fn quit(&mut self) {
        Services::quit(self);
    }

    fn stopping(&mut self, now: Instant) -> usize {
        Services::stopping(self, now)
    }
}

/// The sink of the writes carries the queue of the root, so that the answers of the writes and
/// their end keep their order (ADR 0043, COMP-6, WRITE-2).
impl writer::Told<Msg> for Sink<writes_io::News> {
    fn queue(&self) -> &UnboundedSender<Msg> {
        Sink::queue(self)
    }
}

#[cfg(test)]
#[path = "executor_tests.rs"]
mod executor_tests;

#[cfg(test)]
#[path = "writer_tests.rs"]
mod writer_tests;
