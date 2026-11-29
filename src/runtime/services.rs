//! The services of the runtime: workers that live as long as the program, take commands and
//! send messages when they have something. The find panel has the first one (ADR 0017).
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;

use crate::app::{Cmd, FindCmd, Msg};
use crate::docs::grep::Worker;

pub struct Services {
    /// A service has messages: the loop wakes and takes them.
    wake: Arc<Notify>,
    /// The worker of the find panel, started with its first command.
    finder: Option<Worker>,
}

impl Default for Services {
    fn default() -> Self {
        Self { wake: Arc::new(Notify::new()), finder: None }
    }
}

impl Services {
    /// Wakes the loop when a service has messages.
    pub fn wake(&self) -> Arc<Notify> {
        self.wake.clone()
    }

    /// Gives a command to its service; the command back when no service takes it.
    pub fn take(&mut self, command: Cmd) -> Option<Cmd> {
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
