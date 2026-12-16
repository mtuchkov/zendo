//! The executor of the UI loop (chapter 11 of the zendo book): each command runs away from the
//! loop, and its result comes back as a message (ASYNC-1, ASYNC-5).
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::mpsc::UnboundedSender;

use super::agent_gate::{AgentGate, Release};
use super::guard::guarded;
use super::lane::Lane;
use super::perform::{Context, perform};
use super::services::Services;
use super::writer::{Does, Writer};
#[cfg(test)]
use crate::agent::AgentHandle;
use crate::core::app::{Cmd, Msg, SafeCmd};
use crate::core::{agent as core_agent, app, docs, library, link, tree, writes};
#[cfg(test)]
use crate::docs::disk;
use crate::text::decor::{Decor, Highlight};
use crate::{agent, telemetry};
use std::cell::RefCell;
use std::{mem, thread};
use tokio::sync::Notify;
#[cfg(test)]
use tokio::sync::mpsc;

/// Does one command; the executor of the program uses `perform`, a test a function of its own.
pub(crate) type Perform = fn(Cmd, &Context) -> Vec<Msg>;

/// The time that the exit gives to the commands in order that wait (WRITE-7).
pub const EXIT_LIMIT: Duration = Duration::from_secs(2);

pub struct Executor {
    perform: Perform,
    context: Arc<Context>,
    results: UnboundedSender<Msg>,
    /// The commands whose order counts go to one thread, which does them one by one.
    lane: Lane,
    /// The writes of documents: one queue for each path (WRITE-1, WRITE-2).
    writer: Writer,
    /// The workers that live as long as the program; only the loop uses them.
    services: RefCell<Services>,
    /// The commands for the agent that wait for the writes of their step (COMMAND-7).
    gate: RefCell<AgentGate>,
    /// The sources of the subscriptions of the core.
    sources: RefCell<super::sources::Sources>,
    /// The time budget of the cycle that runs (BUDGET-2), and the digest of the writes of the
    /// frames of this minute (FRAME-9).
    budget: RefCell<super::budget::Budget>,
    minutes: RefCell<super::digest::Minutes>,
    /// `finish` ended the services.
    finished: bool,
    /// The exit gave up the commands that did not end in its time limit (WRITE-7).
    given_up: bool,
    /// The abort handles of the tasks of requests with a ticket (TICKET-8).
    aborts: super::abort::Aborts,
    /// The senders of the results at the start: each thread of a command holds one more.
    #[cfg(test)]
    senders: usize,
}

impl Executor {
    pub fn start(context: Context, results: UnboundedSender<Msg>) -> Self {
        Self::start_with(perform, context, results)
    }

    pub(crate) fn start_with(
        perform: Perform,
        context: Context,
        results: UnboundedSender<Msg>,
    ) -> Self {
        let context = Arc::new(context);
        let cx = Arc::clone(&context);
        // A command that panics gives its failure, and the lane does the next one (FAIL-1).
        let does: Does = Arc::new(move |command| guarded(perform, command, &cx));
        let writer = Writer::start(Arc::clone(&does), results.clone());
        let (to_writer, out, aborts) = (
            writer.clone(),
            results.clone(),
            super::abort::Aborts::default(),
        );
        let lane_aborts = aborts.clone();
        // The lane gives each write of a document to the queue of its path, and does each other
        // command when the writes asked before it are done: a move, a read or a look for a link
        // sees the file as the writes left it (WRITE-1, FILES-13, JUMP-3).
        let lane = Lane::start(move |command| match command {
            note @ Cmd::Docs(docs::Cmd::Writes(_) | docs::Cmd::Conflicts(_)) => {
                to_writer.push(note)
            }
            other => {
                to_writer.settle(None);
                send(
                    &out,
                    super::abort::unless_aborted(&lane_aborts, other, |command| does(command)),
                );
            }
        });
        let services = RefCell::new(Services::new(results.clone(), context.locks.clone()));
        services.borrow_mut().copying.tools = context.copy_tools;
        let sources = RefCell::new(super::sources::Sources::new(results.clone()));
        #[cfg(test)]
        let senders = results.strong_count();
        Self {
            perform,
            context,
            results,
            lane,
            writer,
            services,
            gate: Default::default(),
            sources,
            budget: Default::default(),
            minutes: Default::default(),
            finished: false,
            given_up: false,
            aborts,
            #[cfg(test)]
            senders,
        }
    }

    /// Starts one command and returns at once (COMMAND-6).
    pub fn run(&self, command: Cmd) {
        // A cancel sets the abort handle of the task of its request (TICKET-8), under the guard
        // (COMMAND-10).
        if let Cmd::Safe(SafeCmd::Cancel(task, ticket)) = command {
            return self.safely(SafeCmd::Cancel(task, ticket), |_| {
                self.aborts.abort(task, ticket)
            });
        }
        self.aborts.keep(&command);
        let Some(command) = self.gated(command) else {
            return;
        };
        let Some(command) = self.services.borrow_mut().take(command) else {
            return;
        };
        // A look of the core is in the sequence of the facts of the source of the disk (SUB-3).
        // So is a scan of the tree in the sequence of the source of the tree.
        let command = match command {
            Cmd::Docs(docs::Cmd::Library(library::Cmd::LookAtDisk(look))) => {
                return self.sources.borrow().look_now(look);
            }
            Cmd::Docs(docs::Cmd::Tree(tree::Cmd::ScanTree(scan))) => {
                return self.sources.borrow().scan_now(scan);
            }
            other => other,
        };
        if command.in_order() {
            return self.lane.push(command);
        }
        // The asks of a highlight start a thread for each run that has no parse and whose window
        // the cache has not; the others need none (DOC-3, TICKET-10).
        if let Cmd::Highlight(highlight) = &command
            && !matches!(**highlight, Highlight::Run(..))
        {
            let runs = self
                .context
                .decor
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .begin(highlight);
            return runs
                .into_iter()
                .for_each(|(id, ask)| self.run(Cmd::Highlight(Box::new(Highlight::Run(id, ask)))));
        }
        // A thread of its own, which the end of the program does not wait for: a question to the
        // light model or a walk of a large repository can run long after the quit (ASYNC-3).
        let (perform, cx, out, aborts) = (
            self.perform,
            Arc::clone(&self.context),
            self.results.clone(),
            self.aborts.clone(),
        );
        thread::spawn(move || {
            send(
                &out,
                super::abort::unless_aborted(&aborts, command, |command| {
                    guarded(perform, command, &cx)
                }),
            )
        });
    }

    /// `work` of the safe command `command` on the thread of the loop, before `perform`: a panic
    /// in it sends the failure of the guard to the core (COMMAND-10).
    pub fn safely(&self, command: SafeCmd, work: impl FnOnce(SafeCmd)) {
        super::guard::safe(&self.results, command, work);
    }

    /// A write of a document gets its number; a command for the agent goes, or waits for the
    /// last writes of the notes that its question reads (COMMAND-7).
    fn gated(&self, command: Cmd) -> Option<Cmd> {
        self.release();
        match &command {
            Cmd::Docs(docs::Cmd::Writes(writes::Cmd::Write { path, .. })) => {
                self.writer.expect(path);
            }
            Cmd::Agent(core_agent::Cmd::Link(link::Cmd::Agent(_))) => {
                let releases = self
                    .gate
                    .borrow_mut()
                    .hold(command, &self.writer, self.wake());
                self.apply(releases);
                return None;
            }
            _ => {}
        }
        Some(command)
    }

    /// The commands for the agent whose writes ended go to it (COMMAND-7).
    fn release(&self) {
        let ready = self.gate.borrow_mut().ready();
        self.apply(ready);
    }

    /// A command goes to the agent; a question that did not go is told to the core: a note that
    /// it reads was not written, or the user stopped it, as the agent tells a stopped turn (S72-3).
    fn apply(&self, releases: Vec<Release>) {
        for release in releases {
            match release {
                Release::Send(command) => drop(self.services.borrow_mut().take(command)),
                Release::NotSent { key, why } => {
                    self.tell(Msg::agent(core_agent::Msg::QuestionNotSent { key, why }))
                }
                Release::Stopped(key) => self.tell(Msg::agent(agent::Event::TurnEnd {
                    key,
                    stop: "cancelled".into(),
                })),
            }
        }
    }

    /// The agent of a test: its commands go to the test.
    #[cfg(test)]
    pub(crate) fn adopt_agent(&self, handle: AgentHandle) {
        self.services
            .borrow_mut()
            .adopt_agent(handle, mpsc::unbounded_channel().1);
    }

    /// The cache of the view that the commands fill and the draw reads (DOC-3).
    pub fn decor(&self) -> &Mutex<Decor> {
        &self.context.decor
    }

    /// After a step of the core: its subscriptions; the sources follow them (SUB-2).
    pub fn subscribe(&self, wanted: &[app::Sub]) {
        self.sources
            .borrow_mut()
            .sync(wanted, &mut *self.services.borrow_mut());
        self.services.borrow_mut().servers(wanted);
    }

    /// A message that the loop made itself goes into the queue of the results, as each other
    /// result does (MSG-1).
    pub fn tell(&self, msg: Msg) {
        let _ = self.results.send(msg);
    }

    /// Wakes the loop when a terminal printed.
    pub fn printed(&self) -> Arc<Notify> {
        self.services.borrow().printed()
    }

    /// The screens of the terminals that changed.
    pub fn screens(&self) -> Option<Msg> {
        self.services.borrow_mut().screens()
    }

    /// One record of a measurement of the runtime in the telemetry (BUDGET-7, FRAME-8).
    pub fn measure(&self, record: serde_json::Value) {
        self.services.borrow_mut().telemetry.measure(record);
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

    /// The look at the disk and the walk of the find panel of a test: slow services.
    #[cfg(test)]
    pub(crate) fn slow_services(
        &self,
        look: fn(&disk::Look) -> disk::Seen,
        walk: super::find::Walk,
    ) {
        self.sources.borrow_mut().set_look(look);
        self.services.borrow_mut().walk = walk;
    }

    /// Each look of the core waits until the gate that comes back opens (`Sources::hold_looks`).
    #[cfg(test)]
    pub(crate) fn hold_looks(&self) -> Arc<super::sources::HeldLooks> {
        self.sources.borrow_mut().hold_looks()
    }

    /// The budget of the cycles, for a test that makes each cycle slow.
    pub fn set_budget(&self, budget: super::budget::Budget) {
        *self.budget.borrow_mut() = budget;
    }

    /// The log of the actions of the user that the start of the program opened.
    pub fn set_telemetry(&self, telemetry: telemetry::Telemetry) {
        self.services.borrow_mut().telemetry = telemetry;
    }

    /// Wakes the loop when a service has messages.
    pub fn wake(&self) -> Arc<Notify> {
        self.services.borrow().wake()
    }

    /// The messages that the services have now.
    pub fn service_messages(&self) -> Vec<Msg> {
        self.release();
        self.services.borrow_mut().poll()
    }

    /// At the exit: the log of the actions is written, and the commands in order and the writes of
    /// documents that still wait are done, within `limit` (WRITE-7, TELEM-9). When one that
    /// changes something still runs after the limit, its name comes back for the message of the
    /// caller, which then gives up: a file written in place keeps its backup name~~ (FAIL-7).
    pub fn finish(&mut self, limit: Duration) -> Option<&'static str> {
        let end = Instant::now() + limit;
        let mut board = None;
        if !mem::replace(&mut self.finished, true) {
            // Each way out ends here, a panic too: the digest of the minute goes to the log
            // before it ends (FRAME-9, S81-19).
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

/// Each way out of the loop ends the executor: also an error of the draw and a panic do the
/// writes and the events of the log that end within the time limit (WRITE-7, TELEM-9).
impl Drop for Executor {
    fn drop(&mut self) {
        // The exit gave up already, and a way out with no exit (an error of the draw, a panic)
        // waits only to the time limit too: a write in place that stops keeps its backup, which
        // the next start reconciles (WRITE-7, FAIL-7, S76-2).
        if !self.given_up {
            let _ = self.finish(EXIT_LIMIT);
        }
    }
}

/// The loop can be gone at the exit; its results then have no reader.
fn send(results: &UnboundedSender<Msg>, messages: Vec<Msg>) {
    for message in messages {
        let _ = results.send(message);
    }
}

#[path = "executor_due.rs"]
mod due;
#[path = "executor_late.rs"]
mod late;

#[cfg(test)]
#[path = "executor_tests.rs"]
mod tests;
