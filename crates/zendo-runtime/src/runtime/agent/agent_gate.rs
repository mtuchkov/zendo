//! The commands for the agent, in the order of the core for each thread: a question goes when the
//! last write of each note that it reads ended, and the commands of its thread after it wait
//! behind it (COMMAND-7). A command of another thread, and an answer to a request of the agent, do
//! not wait (S72-4).
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

use tokio::sync::Notify;

use crate::core::agent::NotSent;
use crate::core::app::{Cmd, Msg};
use crate::core::shared::agent::Cmd as AgentCmd;
use crate::core::shared::agent::Event;
use crate::runtime::platform::gate::{Gate, Let};
use crate::runtime::platform::route::Route;
use crate::runtime::platform::writer::Writer;
use std::path::{Path, PathBuf};
use std::thread::Builder;

/// The end of the writes that a question waits for: the failure of the first one that failed. A
/// thread sets it when they end.
type Outcome = Arc<OnceLock<Result<(), String>>>;

/// The gate of the commands for the agent that the router gives the executor (COMMAND-7): over
/// the writer of the documents, whose writes a question waits for; the loop wakes by `wake` when
/// they end.
pub(in crate::runtime) struct AgentGate<R: Route> {
    /// The commands of each thread that wait, in order; a question with the end of its writes.
    held: HashMap<String, VecDeque<(Option<Outcome>, Cmd)>>,
    writer: Writer<R>,
    wake: Arc<Notify>,
}

impl<R: Route> AgentGate<R> {
    pub fn new(writer: Writer<R>, wake: Arc<Notify>) -> Self {
        Self {
            held: HashMap::new(),
            writer,
            wake,
        }
    }
}

impl<R: Route<Cmd = Cmd, Msg = Msg>> Gate<R> for AgentGate<R> {
    /// A command for the agent: what goes now. A question waits for the writes of the notes that
    /// it reads.
    fn hold(&mut self, command: Cmd) -> Vec<Let<R>> {
        let Some(key) = key_of(&command).map(str::to_string) else {
            return vec![Let::Go(command)];
        };
        let stopped = self.stop(&key, &command);
        if !stopped.is_empty() && matches!(for_agent(&command), Some(AgentCmd::Cancel { .. })) {
            return stopped;
        }
        let writer = &self.writer;
        let waits = reads(&command)
            .filter_map(|path| Some((path.to_path_buf(), writer.pending(path)?)))
            .collect::<Vec<_>>();
        let queue = self.held.entry(key).or_default();
        let outcome = (!waits.is_empty()).then(|| watch(waits, writer, Arc::clone(&self.wake)));
        if outcome.is_none() && queue.is_empty() {
            return stopped.into_iter().chain([Let::Go(command)]).collect();
        }
        queue.push_back((outcome, command));
        stopped
    }

    /// The commands from the front of each thread whose writes ended, in order. A question whose
    /// note was not written does not go: the core hears why (S72-3).
    fn ready(&mut self) -> Vec<Let<R>> {
        let mut out = Vec::new();
        for queue in self.held.values_mut() {
            while let Some(end) = queue.front().and_then(|(outcome, _)| {
                outcome.as_ref().map_or(Some(Ok(())), |o| o.get().cloned())
            }) {
                let (_, command) = queue.pop_front().expect("the front of the commands");
                let question = match for_agent(&command) {
                    Some(AgentCmd::Prompt { key, .. }) => Some(key.clone()),
                    _ => None,
                };
                out.push(match (end, question) {
                    (Err(why), Some(key)) => Let::Tell(Msg::agent(NotSent::because(key, why))),
                    _ => Let::Go(command),
                });
            }
        }
        self.held.retain(|_, queue| !queue.is_empty());
        out
    }
}

impl<R: Route<Cmd = Cmd, Msg = Msg>> AgentGate<R> {
    /// A Cancel or a Forget of the thread `key` drops the questions of the thread that wait: the
    /// agent never gets them, and the core hears each as a turn that the user stopped, as the agent
    /// tells a stopped turn (S72-3).
    fn stop(&mut self, key: &str, command: &Cmd) -> Vec<Let<R>> {
        let Some(queue) = self.held.get_mut(key).filter(|_| {
            matches!(
                for_agent(command),
                Some(AgentCmd::Cancel { .. } | AgentCmd::Forget { .. })
            )
        }) else {
            return Vec::new();
        };
        let before = queue.len();
        queue.retain(|(_, c)| !matches!(for_agent(c), Some(AgentCmd::Prompt { .. })));
        (0..before - queue.len())
            .map(|_| {
                Let::Tell(Msg::agent(Event::TurnEnd {
                    key: key.to_string(),
                    stop: "cancelled".into(),
                }))
            })
            .collect()
    }
}

/// The command for the agent that `command` of the link holds (ADR 0010): the commands of the
/// gate.
pub(in crate::runtime) fn for_agent(command: &Cmd) -> Option<&AgentCmd> {
    match command {
        Cmd::Agent(ask) => ask.to_agent(),
        _ => None,
    }
}

/// The thread of a command for the agent; none for a command that goes at once: an answer to a
/// request of the agent names no thread.
fn key_of(command: &Cmd) -> Option<&str> {
    match for_agent(command)? {
        AgentCmd::Prompt { key, .. }
        | AgentCmd::Cancel { key }
        | AgentCmd::Forget { key }
        | AgentCmd::Model { key, .. }
        | AgentCmd::Open { key, .. } => Some(key),
        _ => None,
    }
}

/// The notes that a question reads, which the core names: the files that go with it and the note
/// that its text names (S72-9).
fn reads(command: &Cmd) -> impl Iterator<Item = &Path> {
    let reads = match for_agent(command) {
        Some(AgentCmd::Prompt { reads, .. }) => reads.as_slice(),
        _ => &[],
    };
    reads.iter().map(PathBuf::as_path)
}

/// A thread waits for the writes `waits` and sets the outcome; without a thread, the caller waits:
/// the question is late, not lost.
fn watch<R: Route>(waits: Vec<(PathBuf, u64)>, writer: &Writer<R>, wake: Arc<Notify>) -> Outcome {
    let (outcome, writer) = (Outcome::default(), writer.clone());
    let set = Arc::clone(&outcome);
    let wait = move || {
        let _ = set.set(
            waits
                .iter()
                .try_for_each(|(path, number)| writer.wait_for(path, *number)),
        );
        wake.notify_one();
    };
    let job = Arc::new(Mutex::new(Some(wait)));
    let theirs = Arc::clone(&job);
    let take = |job: &Mutex<Option<_>>| job.lock().unwrap().take();
    let thread = Builder::new().name("zendo-ask".into());
    if thread
        .spawn(move || take(&theirs).into_iter().for_each(|wait| wait()))
        .is_err()
    {
        take(&job).into_iter().for_each(|wait| wait());
    }
    outcome
}

#[cfg(test)]
#[path = "agent_gate_tests.rs"]
mod tests;
