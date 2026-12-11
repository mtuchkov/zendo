//! The commands that a step asks for after the end of the executor: in the end of a way out, the
//! answer of a move releases the move held behind it and the saves held behind that (WRITE-7,
//! B4B-120, B4B-141). They are done here, in their order, until the end of the one limit.
use super::{Executor, guarded, send};
use crate::core::app::Cmd;
use std::sync::Arc;
use std::time::Instant;

impl Executor {
    /// The documents of the writes that the lane held to the end of the exit, behind a command
    /// that did not end: no write of them ran (B4B-173).
    pub fn writes_not_sent(&self) -> Vec<std::path::PathBuf> {
        self.lane.queued_writes()
    }

    /// Does `commands` in their order until `until`: a write of a document goes to the writer;
    /// a move or another command of a file waits for the writes asked before it, runs on a thread
    /// of its own, as in the lane, and its answers go to the results; the wait for it ends at
    /// `until`, and a move that does not end goes on with no one waiting for it (B4B-150). The
    /// commands that did not go, when the time ended.
    pub fn do_late(&self, commands: Vec<Cmd>, until: Instant) -> Vec<Cmd> {
        let mut commands = commands.into_iter();
        while let Some(command) = commands.next() {
            if Instant::now() >= until {
                return std::iter::once(command).chain(commands).collect();
            }
            match command {
                Cmd::WriteNote { ref path, .. } => {
                    let _number = self.writer.expect(path);
                    self.writer.push(command);
                }
                other => {
                    if !self.writer.settle(Some(until)) {
                        return std::iter::once(other).chain(commands).collect();
                    }
                    let (perform, context, results) = (self.perform, Arc::clone(&self.context), self.results.clone());
                    let (ended, end) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        send(&results, guarded(perform, other, &context));
                        let _ = ended.send(());
                    });
                    if end.recv_timeout(until.saturating_duration_since(Instant::now())).is_err() {
                        return commands.collect();
                    }
                }
            }
        }
        self.writer.settle(Some(until));
        Vec::new()
    }
}

#[cfg(test)]
impl Executor {
    /// The music of a test opens the output that plays nothing, in place of the output of the
    /// system: the test plays nothing, and the output opens at once, on a machine with a sound
    /// server and on one with none, as a runner of CI (LOFI-11). Without it, the start of the loop
    /// gets the message of the output only where a player of the system starts.
    pub(crate) fn test_music(&self) {
        self.services.borrow_mut().system_music = crate::music::Output::Test;
    }

    /// No command runs or waits: no command in the lane, no write of a document, and no thread of
    /// a command or of a look of the core that holds a sender of the results. Each answer that
    /// these commands send to the results is there. It does not count what other ways answer: the
    /// services (find, the terminals) answer through `service_messages`, and the commands for the
    /// agent that wait for their writes are held by the gate of the agent. A source of a
    /// subscription or a task of the agent holds a sender as long as it lives: with one, `idle`
    /// stays false, and `drain` fails at its deadline. A test that drains has no subscription.
    pub(crate) fn idle(&self) -> bool {
        self.lane.idle() && self.writer.idle() && self.results.strong_count() == self.senders
    }

    /// Gives each answer in `results` to `take`, which can run more commands, until the executor
    /// is idle and no answer waits: the test then has each answer of its commands (in place of a
    /// time with no answer). At most `WITHIN`.
    pub(crate) async fn drain(&self, results: &mut tokio::sync::mpsc::UnboundedReceiver<crate::core::app::Msg>, mut take: impl FnMut(crate::core::app::Msg)) {
        let end = Instant::now() + crate::testing::waits::WITHIN;
        loop {
            while let Ok(msg) = results.try_recv() {
                take(msg);
            }
            if self.idle() && results.is_empty() {
                return;
            }
            assert!(Instant::now() < end, "not within {:?}: the commands end", crate::testing::waits::WITHIN);
            if let Ok(Some(msg)) = tokio::time::timeout(std::time::Duration::from_millis(10), results.recv()).await {
                take(msg);
            }
        }
    }
}
