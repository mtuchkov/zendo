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
