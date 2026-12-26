//! The executor of the UI loop (chapter 11 of the zendo book): each command runs away from the
//! loop, and its result comes back as a message (ASYNC-1, ASYNC-5). It runs the commands of a
//! program `R`, whose router tells it what to do with each (`Route`, PILLAR-18).
use std::ops::ControlFlow;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::mpsc::UnboundedSender;

use super::gate::{Gate, Let};
use super::lane::Lane;
use super::route::{Route, Serve};
use super::writer::{Does, Writer};
use std::cell::RefCell;
use std::{mem, thread};

/// Does one command; the executor of the program uses `Route::perform`, a test a function of its
/// own.
#[doc(hidden)]
pub type Perform<R> = fn(<R as Route>::Cmd, &<R as Route>::Context) -> Vec<<R as Route>::Msg>;

/// The time that the exit gives to the commands in order that wait (WRITE-7).
pub const EXIT_LIMIT: Duration = Duration::from_secs(2);

pub struct Executor<R: Route> {
    perform: Perform<R>,
    stopped: Stopped,
    context: Arc<R::Context>,
    results: UnboundedSender<R::Msg>,
    /// The commands whose order counts go to one thread, which does them one by one.
    lane: Lane<R::Cmd>,
    /// The writes of documents: one queue for each path (WRITE-1, WRITE-2).
    writer: Writer<R>,
    /// The workers that live as long as the program; only the loop uses them.
    services: RefCell<R::Services>,
    /// The commands for the agent that wait for the writes of their step (COMMAND-7): the gate
    /// that the router gives.
    gate: RefCell<Box<dyn Gate<R> + Send>>,
    /// The sources of the subscriptions of the core.
    sources: RefCell<super::sources::Sources<R::Sub>>,
    /// The time budget of the cycle that runs (BUDGET-2), and the digest of the writes of the
    /// frames of this minute (FRAME-9).
    budget: RefCell<super::budget::Budget>,
    minutes: RefCell<super::digest::Minutes>,
    /// `finish` ended the services.
    finished: bool,
    /// The exit gave up the commands that did not end in its time limit (WRITE-7).
    given_up: bool,
    /// The abort handles of the tasks of requests with a ticket (TICKET-8).
    aborts: super::abort::Aborts<R::Key>,
    /// The senders of the results at the start: each thread of a command holds one more.
    #[cfg(any(test, feature = "testing"))]
    senders: usize,
}

impl<R: Route> Executor<R> {
    /// As `start_with`; `stopped` says whether zendo ends by a panic.
    pub(crate) fn start_stopping(
        doing: (Perform<R>, Stopped),
        context: R::Context,
        results: UnboundedSender<R::Msg>,
    ) -> Self {
        let services = R::services(results.clone(), &context);
        Self::start_served(doing, context, results, services)
    }

    /// As `start_stopping`, with the services `services`, which the router or a test gives.
    pub(crate) fn start_served(
        (perform, stopped): (Perform<R>, Stopped),
        context: R::Context,
        results: UnboundedSender<R::Msg>,
        services: R::Services,
    ) -> Self {
        let context = Arc::new(context);
        let cx = Arc::clone(&context);
        // A command that panics ends zendo in the hook of the panic, and no command is performed
        // from then on (FAIL-9).
        let does: Does<R> =
            Arc::new(move |command| unless_stopped::<R>(stopped, perform, command, &cx));
        let writer = Writer::start(Arc::clone(&does), R::told(&results), R::WRITES);
        let (to_writer, out, aborts) = (
            writer.clone(),
            results.clone(),
            super::abort::Aborts::default(),
        );
        let lane_aborts = aborts.clone();
        // The lane gives each write of a document to the queue of its path, and does each other
        // command when the writes asked before it are done: a move, a read or a look for a link
        // sees the file as the writes left it (WRITE-1, FILES-13, JUMP-3).
        let work = move |command| match command {
            note if (R::WRITES.goes)(&note) => to_writer.push(note),
            other => {
                to_writer.settle(None);
                let key = R::key(&other);
                send(
                    &out,
                    super::abort::unless_aborted(&lane_aborts, (other, key), |command| {
                        does(command)
                    }),
                );
            }
        };
        let lane = Lane::start(work, R::change, R::write_of);
        let services = RefCell::new(services);
        let gate = RefCell::new(R::gate(writer.clone(), services.borrow().wake()));
        let sources = RefCell::new(R::sources(results.clone()));
        #[cfg(any(test, feature = "testing"))]
        let senders = results.strong_count();
        Self {
            perform,
            stopped,
            context,
            results,
            lane,
            writer,
            services,
            gate,
            sources,
            budget: Default::default(),
            minutes: Default::default(),
            finished: false,
            given_up: false,
            aborts,
            #[cfg(any(test, feature = "testing"))]
            senders,
        }
    }

    /// Starts one command and returns at once (COMMAND-6). Once zendo ends by a panic of another
    /// thread, it starts none (FAIL-9).
    pub fn run(&self, command: R::Cmd) {
        if (self.stopped)() {
            return;
        }
        // A cancel sets the abort handle of the task of its request (TICKET-8).
        if let Some(key) = R::cancel(&command) {
            return self.aborts.abort(key);
        }
        self.aborts.keep(R::key(&command));
        let Some(command) = self.gated(command) else {
            return;
        };
        let Some(command) = self.services.borrow_mut().take(command) else {
            return;
        };
        // A look of the core is in the sequence of the facts of the source of the disk (SUB-3).
        // So is a scan of the tree in the sequence of the source of the tree.
        let command = match R::to_sources(command) {
            ControlFlow::Break(asked) => return self.sources.borrow().now(asked),
            ControlFlow::Continue(command) => command,
        };
        if R::in_order(&command) {
            return self.lane.push(command);
        }
        // A command that spreads into others, such as the asks of a highlight, starts each of
        // them (DOC-3, TICKET-10).
        let command = match R::spread(command, &self.context) {
            ControlFlow::Break(each) => return each.into_iter().for_each(|one| self.run(one)),
            ControlFlow::Continue(command) => command,
        };
        // A thread of its own, which the end of the program does not wait for: a question to the
        // light model or a walk of a large repository can run long after the quit (ASYNC-3).
        let (perform, stopped, cx, out, aborts) = (
            self.perform,
            self.stopped,
            Arc::clone(&self.context),
            self.results.clone(),
            self.aborts.clone(),
        );
        let key = R::key(&command);
        thread::spawn(move || {
            send(
                &out,
                super::abort::unless_aborted(&aborts, (command, key), |command| {
                    unless_stopped::<R>(stopped, perform, command, &cx)
                }),
            )
        });
    }

    /// A write of a document gets its number, by the path that the router gives; a command of
    /// the gate goes, or waits for the last writes of the notes that it reads (COMMAND-7).
    fn gated(&self, command: R::Cmd) -> Option<R::Cmd> {
        self.release();
        if let Some(path) = R::write_of(&command) {
            self.writer.expect(path);
        }
        if !R::to_gate(&command) {
            return Some(command);
        }
        let lets = self.gate.borrow_mut().hold(command);
        self.apply(lets);
        None
    }

    /// The commands of the gate whose writes ended go (COMMAND-7).
    fn release(&self) {
        let ready = self.gate.borrow_mut().ready();
        self.apply(ready);
    }

    /// A command that the gate let go goes to its service; one that did not go is told to the
    /// core, with the answer that the gate gives (S72-3).
    fn apply(&self, lets: Vec<Let<R>>) {
        for let_go in lets {
            match let_go {
                Let::Go(command) => drop(self.services.borrow_mut().take(command)),
                Let::Tell(answer) => send(&self.results, vec![answer]),
            }
        }
    }

    /// What the commands need to run: the cache of the view that the commands fill and the draw
    /// reads is in it (DOC-3).
    pub fn context(&self) -> &R::Context {
        &self.context
    }

    /// The queue of the results: a message that the loop made itself goes into it, as each other
    /// result does (MSG-1, COMP-6, ADR 0043).
    pub fn results(&self) -> &UnboundedSender<R::Msg> {
        &self.results
    }

    /// After a step of the core: its subscriptions; the sources follow them (SUB-2).
    pub fn subscribe(&self, wanted: &[R::Sub]) {
        R::subscribe(
            &mut self.sources.borrow_mut(),
            &mut self.services.borrow_mut(),
            wanted,
        );
    }

    /// One record of a measurement of the runtime in the telemetry (BUDGET-7, FRAME-8).
    pub fn measure(&self, record: serde_json::Value) {
        self.services.borrow_mut().measure(record);
    }

    /// The `update` of a message of the type `kind` ran in `span` (BUDGET-2, BUDGET-6).
    pub fn updated(&self, kind: &'static str, span: (Instant, Instant)) {
        let record = self.budget.borrow_mut().updated(kind, span);
        record.into_iter().for_each(|record| self.measure(record));
    }

    /// The loop waits with no draw (BUDGET-2).
    pub fn waits(&self) {
        self.budget.borrow_mut().waits();
    }

    /// The `view` filled the buffer of the frame in `span`: the cycle ends (BUDGET-2, BUDGET-3).
    pub fn viewed(&self, span: (Instant, Instant)) {
        let (_, record) = self.budget.borrow_mut().viewed(span);
        record.into_iter().for_each(|record| self.measure(record));
    }

    /// A write of a frame in minute `minute` took `took`: the digest of the minute before goes
    /// to the telemetry (FRAME-5, FRAME-9).
    pub fn wrote(&self, minute: i64, took: Duration) {
        let record = self.minutes.borrow_mut().add(minute, took);
        record.into_iter().for_each(|record| self.measure(record));
    }

    /// The budget of the cycles, for a test that makes each cycle slow.
    pub fn set_budget(&self, budget: super::budget::Budget) {
        *self.budget.borrow_mut() = budget;
    }

    /// The log of the actions of the user that the start of the program opened.
    pub fn set_telemetry(&self, telemetry: <R::Services as Serve<R>>::Telemetry) {
        self.services.borrow_mut().set_telemetry(telemetry);
    }

    /// The version of zendo that the services name, which the root gives at the start (ADR 0049).
    pub fn set_version(&self, version: &'static str) {
        self.services.borrow_mut().set_version(version);
    }

    /// At the exit: the log of the actions is written, and the commands in order and the writes of
    /// documents that still wait are done, within `limit` (WRITE-7, TELEM-9). When one that
    /// changes something still runs after the limit, its name comes back for the message of the
    /// caller, which then gives up: a file written in place keeps its backup name~~ (FAIL-7).
    pub fn finish(&mut self, limit: Duration) -> Option<&'static str> {
        let end = Instant::now() + limit;
        let mut board = None;
        if !mem::replace(&mut self.finished, true) {
            // Each way out but a panic ends here: the digest of the minute goes to the log before
            // it ends (FRAME-9, S81-19).
            let last = self.minutes.borrow_mut().flush();
            // The records that the limit dropped and that no record counted go too (S81-90).
            let dropped = self.budget.borrow_mut().dropped();
            last.into_iter()
                .chain(dropped)
                .for_each(|record| self.measure(record));
            board = self.services.borrow_mut().finish(end);
        }
        // The lane gets the rest of the one limit of the exit, after the terminals and the
        // telemetry (B4B-3).
        if let Some(change) = self
            .lane
            .close(end.saturating_duration_since(Instant::now()))
        {
            return Some(change);
        }
        (!self.writer.settle(Some(end)))
            .then_some("the write of a document")
            .or(board)
    }

    /// The exit ends at its time limit: the drop does not wait for a command that still runs
    /// (WRITE-7).
    pub fn give_up(&mut self) {
        self.given_up = true;
    }
}

/// Each way out of the loop but a panic ends the executor: also an error of the draw does the
/// writes and the events of the log that end within the time limit (WRITE-7, TELEM-9). A panic
/// ends the program in its hook, and no thread unwinds to here (FAIL-9).
impl<R: Route> Drop for Executor<R> {
    fn drop(&mut self) {
        // The exit gave up already, and a way out with no exit (an error of the draw) waits only
        // to the time limit too: a write in place that stops keeps its backup, which
        // the next start reconciles (WRITE-7, FAIL-7, S76-2).
        if !self.given_up {
            let _ = self.finish(EXIT_LIMIT);
        }
    }
}

/// The loop can be gone at the exit; its results then have no reader.
fn send<M>(results: &UnboundedSender<M>, messages: Vec<M>) {
    for message in messages {
        let _ = results.send(message);
    }
}

#[path = "executor_due.rs"]
mod due;
#[path = "executor_stop.rs"]
mod stop;
pub(crate) use stop::{Stopped, unless_stopped};

#[path = "executor_late.rs"]
mod late;
#[path = "executor_news.rs"]
mod news;
#[cfg(any(test, feature = "testing"))]
#[path = "executor_hooks.rs"]
mod test_hooks;

#[cfg(test)]
#[path = "executor_tests.rs"]
mod tests;
