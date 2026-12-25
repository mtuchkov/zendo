//! The commands for the agent, in the order of the core for each thread: a question goes when the
//! last write of each note that it reads ended, and the commands of its thread after it wait
//! behind it (COMMAND-7). A command of another thread, and an answer to a request of the agent, do
//! not wait (S72-4).
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};
use zendo_core::core::agent::LinkCmd;

use tokio::sync::Notify;

use crate::core::agent as core_agent;
use crate::core::app::Cmd;
use crate::core::shared::agent::Cmd as AgentCmd;
use crate::runtime::platform::writer::Writer;
use std::path::{Path, PathBuf};
use std::thread::Builder;

/// The end of the writes that a question waits for: the failure of the first one that failed. A
/// thread sets it when they end.
type Outcome = Arc<OnceLock<Result<(), String>>>;

/// What the executor does with a command for the agent.
#[derive(Debug)]
pub(in crate::runtime) enum Release {
    /// The command goes to the agent now.
    Send(Cmd),
    /// The question of the thread did not go: the write of a note that it reads failed.
    NotSent { key: String, why: String },
    /// The question of the thread did not go: the user stopped it while it waited (S72-3).
    Stopped(String),
}

#[derive(Default)]
pub(in crate::runtime) struct AgentGate {
    /// The commands of each thread that wait, in order; a question with the end of its writes.
    held: HashMap<String, VecDeque<(Option<Outcome>, Cmd)>>,
}

impl AgentGate {
    /// A command for the agent: what goes now. A question waits for the writes of the notes that
    /// it reads, and the loop wakes by `wake` when they end.
    pub fn hold(&mut self, command: Cmd, writer: &Writer, wake: Arc<Notify>) -> Vec<Release> {
        let Some(key) = key_of(&command).map(str::to_string) else {
            return vec![Release::Send(command)];
        };
        let stopped = self.stop(&key, &command);
        if !stopped.is_empty() && matches!(for_agent(&command), Some(AgentCmd::Cancel { .. })) {
            return stopped;
        }
        let waits = reads(&command)
            .filter_map(|path| Some((path.to_path_buf(), writer.pending(path)?)))
            .collect::<Vec<_>>();
        let queue = self.held.entry(key).or_default();
        let outcome = (!waits.is_empty()).then(|| watch(waits, writer, wake));
        if outcome.is_none() && queue.is_empty() {
            return stopped
                .into_iter()
                .chain([Release::Send(command)])
                .collect();
        }
        queue.push_back((outcome, command));
        stopped
    }

    /// The commands from the front of each thread whose writes ended, in order.
    pub fn ready(&mut self) -> Vec<Release> {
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
                    (Err(why), Some(key)) => Release::NotSent { key, why },
                    _ => Release::Send(command),
                });
            }
        }
        self.held.retain(|_, queue| !queue.is_empty());
        out
    }

    /// A Cancel or a Forget of the thread `key` drops the questions of the thread that wait: the
    /// agent never gets them (S72-3).
    fn stop(&mut self, key: &str, command: &Cmd) -> Vec<Release> {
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
            .map(|_| Release::Stopped(key.to_string()))
            .collect()
    }
}

/// The command for the agent that `command` of the link holds (ADR 0010).
fn for_agent(command: &Cmd) -> Option<&AgentCmd> {
    match command {
        Cmd::Agent(core_agent::Cmd::Link(LinkCmd::Agent(cmd))) => Some(cmd),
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
fn watch(waits: Vec<(PathBuf, u64)>, writer: &Writer, wake: Arc<Notify>) -> Outcome {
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
