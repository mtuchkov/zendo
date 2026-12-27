//! The commands that a step asks for after the end of the executor: in the end of a way out, the
//! answer of a move releases the move held behind it and the saves held behind that (WRITE-7,
//! B4B-120, B4B-141). They are done here, in their order, until the end of the one limit.
use super::super::route::Route;
use super::{Executor, send, unless_stopped};
use std::path::PathBuf;
use std::sync::{Arc, mpsc};
#[cfg(any(test, feature = "testing"))]
use std::time::Duration;
use std::time::Instant;
use std::{iter, thread};
#[cfg(any(test, feature = "testing"))]
use tokio::sync::mpsc::UnboundedReceiver;
#[cfg(any(test, feature = "testing"))]
use tokio::time;

impl<R: Route> Executor<R> {
    /// The documents of the writes that the lane held to the end of the exit, behind a command
    /// that did not end: no write of them ran (B4B-173).
    pub fn writes_not_sent(&self) -> Vec<PathBuf> {
        self.lane.queued_writes()
    }

    /// Does `commands` in their order until `until`: a write of a document goes to the writer;
    /// a move or another command of a file waits for the writes asked before it, runs on a thread
    /// of its own, as in the lane, and its answers go to the results; the wait for it ends at
    /// `until`, and a move that does not end goes on with no one waiting for it (B4B-150). The
    /// commands that did not go, when the time ended.
    pub fn do_late(&self, commands: Vec<R::Cmd>, until: Instant) -> Vec<R::Cmd> {
        let mut commands = commands.into_iter();
        while let Some(command) = commands.next() {
            if Instant::now() >= until {
                return iter::once(command).chain(commands).collect();
            }
            match R::write_of(&command).cloned() {
                Some(path) => {
                    let _number = self.writer.expect(&path);
                    self.writer.push(command);
                }
                None => {
                    if !self.writer.settle(Some(until)) {
                        return iter::once(command).chain(commands).collect();
                    }
                    let (perform, stopped, context, results) = (
                        self.perform,
                        self.stopped,
                        Arc::clone(&self.context),
                        self.results.clone(),
                    );
                    let (ended, end) = mpsc::channel();
                    thread::spawn(move || {
                        send(
                            &results,
                            unless_stopped::<R>(stopped, perform, command, &context),
                        );
                        let _ = ended.send(());
                    });
                    if end
                        .recv_timeout(until.saturating_duration_since(Instant::now()))
                        .is_err()
                    {
                        return commands.collect();
                    }
                }
            }
        }
        self.writer.settle(Some(until));
        Vec::new()
    }
}

/// The longest wait of a hook of a test for the commands to end (`WITHIN` of the tests).
#[cfg(any(test, feature = "testing"))]
const WITHIN: Duration = Duration::from_secs(30);

/// The hooks of a test of a program over the executor (ADR 0049).
#[cfg(any(test, feature = "testing"))]
impl<R: Route> Executor<R> {
    /// No command runs or waits: no command in the lane, no write of a document, and no thread of
    /// a command or of a look of the core that holds a sender of the results. Each answer that
    /// these commands send to the results is there. It does not count what other ways answer: the
    /// services (find, the terminals) answer through `service_messages`, and the commands for the
    /// agent that wait for their writes are held by the gate of the agent. A source of a
    /// subscription or a task of the agent holds a sender as long as it lives: with one, `idle`
    /// stays false, and `drain` fails at its deadline. A test that drains has no subscription.
    /// So does the journal worker of the board once its first ask started it: `idle` then stays
    /// false for as long as the worker lives.
    pub fn idle(&self) -> bool {
        self.lane.idle() && self.writer.idle() && self.results.strong_count() == self.senders
    }

    /// Gives each answer in `results` to `take`, which can run more commands, until the executor
    /// is idle and no answer waits: the test then has each answer of its commands (in place of a
    /// time with no answer). At most `WITHIN`.
    pub async fn drain(
        &self,
        results: &mut UnboundedReceiver<R::Msg>,
        mut take: impl FnMut(R::Msg),
    ) {
        let end = Instant::now() + WITHIN;
        loop {
            while let Ok(msg) = results.try_recv() {
                take(msg);
            }
            if self.idle() && results.is_empty() {
                return;
            }
            assert!(
                Instant::now() < end,
                "not within {WITHIN:?}: the commands end"
            );
            if let Ok(Some(msg)) = time::timeout(Duration::from_millis(10), results.recv()).await {
                take(msg);
            }
        }
    }
}
