//! What the executor knows of the commands of the program: the router at the runtime root
//! implements it, so that the executor, the lane, the writer, the gate and the table of the
//! aborts name no command, message or ticket of the core (PILLAR-18). A ticket stays inside the
//! command of its pillar; the executor sees only the key of the abort handle (TICKET-1,
//! TICKET-8).
use super::gate::Gate;
use super::sources::{Asked, Sources};
use super::writer::{self, Writer};
use std::fmt::Debug;
use std::hash::Hash;
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Notify;
use tokio::sync::mpsc::UnboundedSender;

/// The commands, the messages and the subscriptions of a program, with what the executor does
/// with each command.
pub trait Route: Sized + 'static {
    /// A command of the program.
    type Cmd: Debug + Send + 'static;
    /// A message of the program: the answer of a command comes as one.
    type Msg: Debug + Send + 'static;
    /// A subscription of the program.
    type Sub: Debug + 'static;
    /// What the commands of the program need to run: the folder, the locks, the caches.
    type Context: Send + Sync + 'static;
    /// The key of the abort handle of the task of a request with a ticket (TICKET-8).
    type Key: Copy + Eq + Hash + Send + 'static;
    /// The workers that live as long as the program.
    type Services: Serve<Self>;

    /// What the router tells the writer of the documents (WRITE-1, WRITE-2).
    const WRITES: writer::Keys<Self>;

    /// Does one command of the program in `context`: its answers.
    fn perform(command: Self::Cmd, context: &Self::Context) -> Vec<Self::Msg>;
    /// The key of the request that a cancel of the core names (TICKET-6, TICKET-7); none for
    /// another command.
    fn cancel(command: &Self::Cmd) -> Option<Self::Key>;
    /// The key of the abort handle of `command`; none for a command with no ticket.
    fn key(command: &Self::Cmd) -> Option<Self::Key>;
    /// The command goes to the lane: its order counts (WRITE-1).
    fn in_order(command: &Self::Cmd) -> bool;
    /// What the user loses when `command` is not done at the exit; none when it only gives an
    /// answer (WRITE-7).
    fn change(command: &Self::Cmd) -> Option<&'static str>;
    /// The quit waits for `command`, a change in order (WRITE-7); by default each change.
    fn awaited(command: &Self::Cmd) -> bool {
        Self::change(command).is_some()
    }
    /// The path of the write of a document that `command` is.
    fn write_of(command: &Self::Cmd) -> Option<&PathBuf>;
    /// The file that `command` writes, when it is held in the lane and never runs: the words of
    /// the exit name it as not saved, with no backup (B4B-173); by default the write of a document.
    fn unsent_of(command: &Self::Cmd) -> Option<&PathBuf> {
        Self::write_of(command)
    }
    /// A command of a file that the end of a way out still does, with the writes (B4B-120).
    fn of_files(command: &Self::Cmd) -> bool;
    /// A command of the gate, which waits for the writes of its step (COMMAND-7).
    fn to_gate(command: &Self::Cmd) -> bool;
    /// The gate over the writer `writer`; the loop wakes by `wake` when the writes end.
    fn gate(writer: Writer<Self>, wake: Arc<Notify>) -> Box<dyn Gate<Self> + Send>;
    /// A look or a scan goes to the sources, in the sequence of their facts (SUB-3).
    fn to_sources(command: Self::Cmd) -> ControlFlow<Asked, Self::Cmd>;
    /// The commands that `command` spreads into, each of which runs on its own (DOC-3,
    /// TICKET-10); the command itself when it spreads into none.
    fn spread(
        command: Self::Cmd,
        context: &Self::Context,
    ) -> ControlFlow<Vec<Self::Cmd>, Self::Cmd>;
    /// The type of the message `msg`, for the budget (BUDGET-2).
    fn kind(msg: &Self::Msg) -> &'static str;
    /// The outlet of the end of the requests of a path of the writer, into `results` (ADR 0043).
    fn told(results: &UnboundedSender<Self::Msg>) -> Box<dyn writer::Told<Self::Msg>>;
    /// The services of the program, which answer into `results`.
    fn services(results: UnboundedSender<Self::Msg>, context: &Self::Context) -> Self::Services;
    /// The sources of the subscriptions, which tell into `results`.
    fn sources(results: UnboundedSender<Self::Msg>) -> Sources<Self::Sub>;
    /// The sources and the services follow the subscriptions `wanted` (SUB-2).
    fn subscribe(
        sources: &mut Sources<Self::Sub>,
        services: &mut Self::Services,
        wanted: &[Self::Sub],
    );
}

/// The workers that live as long as the program, as the executor uses them.
pub trait Serve<R: Route> {
    /// The log of the actions of the user, which the start of the program opens.
    type Telemetry;

    /// A command that a worker takes; the command itself when no worker takes it.
    fn take(&mut self, command: R::Cmd) -> Option<R::Cmd>;
    /// Wakes the loop when a service has messages.
    fn wake(&self) -> Arc<Notify>;
    /// Wakes the loop when a terminal printed.
    fn printed(&self) -> Arc<Notify>;
    /// The screens of the terminals that changed, as one message.
    fn screens(&mut self) -> Option<R::Msg>;
    /// The messages that the services have now.
    fn poll(&mut self) -> Vec<R::Msg>;
    /// The work of the services at the time `now` (TELEM-8).
    fn tick(&mut self, now: Instant);
    /// The time of the next record of the log of the actions that is due.
    fn due(&mut self) -> Option<Instant>;
    /// One record of a measurement in the log of the actions (BUDGET-7, FRAME-8).
    fn measure(&mut self, record: serde_json::Value);
    /// The log of the actions of the user that the start of the program opened.
    fn set_telemetry(&mut self, telemetry: Self::Telemetry);
    /// The version of zendo that the services name (ADR 0049).
    fn set_version(&mut self, version: &'static str);
    /// The end of the services within `until`: what did not end (WRITE-7).
    fn finish(&mut self, until: Instant) -> Option<&'static str>;
    /// The notice of the quit, once its steps decided it: each service takes no new work and
    /// finishes what it holds, and the programs of the terminals get their hang-up (WRITE-46).
    fn quit(&mut self);
    /// The programs and works that still stop at `now` after the notice of the quit; a program
    /// that did not end within its limit is killed (WRITE-47).
    fn stopping(&mut self, now: Instant) -> usize;
}
