//! The services of the runtime: workers that live as long as the program, take commands and
//! send messages when they have something: the find worker (ADR 0017) and the process of the
//! agent (ADR 0010).
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::agent::{AgentHandle, Event};
use crate::app::{Cmd, FindCmd, Msg};
use crate::docs::grep::Worker;

pub struct Services {
    /// Where the messages of the services go: the loop reads the other end.
    sink: UnboundedSender<Msg>,
    /// The find worker has messages: the loop wakes and takes them.
    wake: Arc<Notify>,
    /// The worker of the find panel, started with its first command.
    finder: Option<Worker>,
    /// The process of the agent, while one was started.
    agent: Option<AgentHandle>,
}

impl Services {
    pub fn new(sink: UnboundedSender<Msg>) -> Self {
        Self { sink, wake: Arc::new(Notify::new()), finder: None, agent: None }
    }

    /// An agent process that runs: its commands go to it, and its events come as messages.
    pub fn adopt_agent(&mut self, handle: AgentHandle, mut events: UnboundedReceiver<Event>) {
        self.agent = Some(handle);
        let sink = self.sink.clone();
        tokio::spawn(async move {
            while let Some(event) = events.recv().await {
                if sink.send(Msg::Agent(event)).is_err() {
                    break;
                }
            }
        });
    }

    fn agent(&mut self, command: Cmd) -> Option<Cmd> {
        match command {
            Cmd::StartAgent { command, env, root, log } => {
                // The folder of the log is a folder of zendo itself.
                let _ = log.parent().map(std::fs::create_dir_all);
                let (handle, events) = crate::agent::spawn(command, env, root, Some(log));
                self.adopt_agent(handle, events);
            }
            Cmd::Agent(command) => drop(self.agent.as_ref().map(|agent| agent.send(command))),
            other => return Some(other),
        }
        None
    }

    /// Wakes the loop when a service has messages.
    pub fn wake(&self) -> Arc<Notify> {
        self.wake.clone()
    }

    /// Gives a command to its service; the command back when no service takes it.
    pub fn take(&mut self, command: Cmd) -> Option<Cmd> {
        let command = self.agent(command)?;
        let Cmd::Find(find) = command else { return Some(command) };
        let wake = self.wake.clone();
        let finder = self.finder.get_or_insert_with(|| Worker::start(wake));
        match find {
            FindCmd::Walk(roots) => finder.walk(roots),
            FindCmd::Search { seq, ask } => finder.search(seq, ask),
            FindCmd::Stop { seq } => finder.stop(seq),
        }
        None
    }

    /// The messages that the services have now, without a wait.
    pub fn poll(&mut self) -> Vec<Msg> {
        self.finder.iter().flat_map(Worker::poll).map(Msg::Found).collect()
    }

    /// The next message of a service, after a wait of at most `timeout`: for a test.
    pub fn wait(&mut self, timeout: Duration) -> Option<Msg> {
        self.finder.as_ref()?.wait(timeout).map(Msg::Found)
    }
}

#[cfg(test)]
#[path = "services_tests.rs"]
mod tests;
