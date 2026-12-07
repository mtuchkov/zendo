//! The commands for the agent, in the order of the core: a question that follows the write of a
//! note in one step goes when that write ends, and the commands for the agent after it wait
//! behind it (COMMAND-7).
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

use tokio::sync::Notify;

use super::writer::Writer;
use crate::core::app::Cmd;

/// True when the writes that a question waits for wrote their files; a thread sets it when they
/// end.
type Outcome = Arc<OnceLock<bool>>;

#[derive(Default)]
pub(super) struct AgentGate {
    /// The writes of documents that this step asked for: the path and the number of each.
    step: Vec<(PathBuf, u64)>,
    /// The commands for the agent that wait, in order; a question with the outcome of its writes.
    held: VecDeque<(Option<Outcome>, Cmd)>,
}

impl AgentGate {
    /// This step asked for the write `number` of `path`.
    pub fn wrote(&mut self, path: PathBuf, number: u64) {
        self.step.push((path, number));
    }

    /// The next commands are of another step.
    pub fn end_step(&mut self) {
        self.step.clear();
    }

    /// A command for the agent: it goes now, or it waits, and the loop wakes by `wake` when the
    /// writes that it waits for end.
    pub fn hold(&mut self, command: Cmd, writer: &Writer, wake: Arc<Notify>) -> Option<Cmd> {
        let outcome = match &command {
            Cmd::Agent(crate::agent::Cmd::Prompt { .. }) if !self.step.is_empty() => Some(self.watch(writer, wake)),
            _ if self.held.is_empty() => return Some(command),
            _ => None,
        };
        self.held.push_back((outcome, command));
        None
    }

    /// The commands from the front whose writes ended, in order: Ok to send, Err with the thread
    /// of a question whose note was not written, which does not go.
    pub fn ready(&mut self) -> Vec<Result<Cmd, String>> {
        let mut out = Vec::new();
        while let Some(wrote) = self.held.front().and_then(|(outcome, _)| outcome.as_ref().map_or(Some(true), |o| o.get().copied())) {
            let (_, command) = self.held.pop_front().expect("the front of the commands");
            out.push(match command {
                Cmd::Agent(crate::agent::Cmd::Prompt { key, .. }) if !wrote => Err(key),
                command => Ok(command),
            });
        }
        out
    }

    /// A thread waits for the writes of this step and sets the outcome; without a thread, the
    /// caller waits: the question is late, not lost.
    fn watch(&self, writer: &Writer, wake: Arc<Notify>) -> Outcome {
        let (outcome, writes, writer) = (Outcome::default(), self.step.clone(), writer.clone());
        let set = Arc::clone(&outcome);
        let wait = move || {
            let wrote = writes.iter().all(|(path, number)| writer.wait_for(path, *number));
            let _ = set.set(wrote);
            wake.notify_one();
        };
        let job = Arc::new(std::sync::Mutex::new(Some(wait)));
        let theirs = Arc::clone(&job);
        let take = |job: &std::sync::Mutex<Option<_>>| job.lock().unwrap_or_else(|e| e.into_inner()).take();
        let thread = std::thread::Builder::new().name("zendo-ask".into());
        if thread.spawn(move || take(&theirs).into_iter().for_each(|wait| wait())).is_err() {
            take(&job).into_iter().for_each(|wait| wait());
        }
        outcome
    }
}
