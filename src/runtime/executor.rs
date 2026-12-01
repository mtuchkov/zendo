//! The executor of the UI loop (chapter 11 of the zendo book): each command runs away from the
//! loop, and its result comes back as a message (ASYNC-1, ASYNC-5).
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;

use tokio::sync::mpsc::UnboundedSender;

use super::perform::{Context, perform};
use super::services::Services;
use crate::core::app::{Cmd, Msg};

/// Does one command; the executor of the program uses `perform`, a test a function of its own.
type Perform = fn(Cmd, &Context) -> Vec<Msg>;

pub struct Executor {
    perform: Perform,
    context: Arc<Context>,
    results: UnboundedSender<Msg>,
    /// The commands whose order counts go to one thread, which does them one by one.
    ordered: Option<Sender<Cmd>>,
    worker: Option<JoinHandle<()>>,
    /// The workers that live as long as the program; only the loop uses them.
    services: std::cell::RefCell<Services>,
    /// The sources of the subscriptions of the core.
    sources: std::cell::RefCell<super::sources::Sources>,
}

impl Executor {
    pub fn start(context: Context, results: UnboundedSender<Msg>) -> Self {
        Self::start_with(perform, context, results)
    }

    fn start_with(perform: Perform, context: Context, results: UnboundedSender<Msg>) -> Self {
        let context = Arc::new(context);
        let (ordered, commands) = channel::<Cmd>();
        let (cx, out) = (Arc::clone(&context), results.clone());
        let worker = std::thread::Builder::new().name("zendo-ordered".into()).spawn(move || {
            for command in commands {
                send(&out, perform(command, &cx));
            }
        });
        let services = std::cell::RefCell::new(Services::new(results.clone()));
        let sources = std::cell::RefCell::new(super::sources::Sources::new(results.clone()));
        Self { perform, context, results, ordered: Some(ordered), worker: worker.ok(), services, sources }
    }

    /// Starts one command and returns at once (COMMAND-6).
    pub fn run(&self, command: Cmd) {
        let Some(command) = self.services.borrow_mut().take(command) else { return };
        // A look of the core is in the sequence of the facts of the source of the disk (SUB-3).
        let command = match command {
            Cmd::LookAtDisk(look) => return self.sources.borrow().look_now(look),
            other => other,
        };
        if command.in_order() {
            if let Some(ordered) = &self.ordered {
                let _ = ordered.send(command);
            }
            return;
        }
        // A thread of its own, which the end of the program does not wait for: a question to the
        // light model or a walk of a large repository can run long after the quit (ASYNC-3).
        let (perform, cx, out) = (self.perform, Arc::clone(&self.context), self.results.clone());
        std::thread::spawn(move || send(&out, perform(command, &cx)));
    }

    /// After a step of the core: its subscriptions; the sources follow them (SUB-2).
    pub fn subscribe(&self, wanted: &[crate::core::app::Sub]) {
        self.sources.borrow_mut().sync(wanted, &mut *self.services.borrow_mut());
    }

    /// A message that the loop made itself goes into the queue of the results, as each other
    /// result does (MSG-1).
    pub fn tell(&self, msg: Msg) {
        let _ = self.results.send(msg);
    }

    /// Wakes the loop when a terminal printed.
    pub fn printed(&self) -> Arc<tokio::sync::Notify> {
        self.services.borrow().printed()
    }

    /// The screens of the terminals that changed.
    pub fn screens(&self) -> Option<Msg> {
        self.services.borrow_mut().screens()
    }

    /// What is new in the terminals, at a tick of the loop; the services that write at
    /// intervals do so.
    pub fn term_news(&self) -> Option<Msg> {
        let mut services = self.services.borrow_mut();
        services.tick();
        services.term_news()
    }

    /// The log of the actions of the user that the start of the program opened.
    pub fn set_telemetry(&self, telemetry: crate::telemetry::Telemetry) {
        self.services.borrow_mut().telemetry = telemetry;
    }

    /// Wakes the loop when a service has messages.
    pub fn wake(&self) -> Arc<tokio::sync::Notify> {
        self.services.borrow().wake()
    }

    /// The messages that the services have now.
    pub fn service_messages(&self) -> Vec<Msg> {
        self.services.borrow_mut().poll()
    }

    /// At the exit: the commands in order that still wait are done before this returns.
    pub fn finish(&mut self) {
        self.services.borrow_mut().finish();
        self.ordered = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// The loop can be gone at the exit; its results then have no reader.
fn send(results: &UnboundedSender<Msg>, messages: Vec<Msg>) {
    for message in messages {
        let _ = results.send(message);
    }
}

#[cfg(test)]
#[path = "executor_tests.rs"]
mod tests;
