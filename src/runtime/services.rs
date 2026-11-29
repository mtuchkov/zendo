//! The services of the runtime: workers that live as long as the program, take commands and
//! send messages when they have something: the find worker (ADR 0017) and the process of the
//! agent (ADR 0010).
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::agent::{AgentHandle, Event};
use crate::app::{Cmd, FindCmd, Msg, TermCmd};
use crate::docs::grep::Worker;
use crate::session::{Resume, Sessions};

pub struct Services {
    /// Where the messages of the services go: the loop reads the other end.
    sink: UnboundedSender<Msg>,
    /// The find worker has messages: the loop wakes and takes them.
    wake: Arc<Notify>,
    /// The worker of the find panel, started with its first command.
    finder: Option<Worker>,
    /// The process of the agent, while one was started.
    agent: Option<AgentHandle>,
    /// The Claude Code sessions and the shells in their terminals.
    terms: Sessions,
    /// The scanner of the process tree: whether it reads now, and the groups of the model.
    procs: Arc<std::sync::Mutex<(bool, Vec<u32>)>>,
    scans: bool,
    /// The log of the actions of the user; off until the start of the program turns it on
    /// (USAGE-1, TELEM-12).
    pub telemetry: crate::telemetry::Telemetry,
    /// The player of the lofi music, with its audio thread.
    player: crate::music::Player,
}

impl Services {
    pub fn new(sink: UnboundedSender<Msg>) -> Self {
        Self { sink, wake: Arc::new(Notify::new()), finder: None, agent: None, terms: Sessions::default(), procs: Arc::default(), scans: false, telemetry: Default::default(), player: Default::default() }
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

    /// The model wants the scans of the process tree, or not, and lists `groups`. The scanner
    /// reads the tree once a second on a thread of its own while the scans are wanted, and
    /// sends each scan as a message (ADR 0009, ADR 0016, ADR 0023).
    fn watch_procs(&mut self, wanted: bool, groups: Vec<u32>) {
        *self.procs.lock().unwrap_or_else(|e| e.into_inner()) = (wanted, groups);
        if std::mem::replace(&mut self.scans, true) {
            return;
        }
        let (told, sink) = (self.procs.clone(), self.sink.clone());
        std::thread::spawn(move || {
            loop {
                // A process that started a moment ago has no child yet: the scan waits first,
                // so that its label is the command that it runs (BG-1).
                std::thread::sleep(Duration::from_secs(1));
                let (wanted, groups) = told.lock().unwrap_or_else(|e| e.into_inner()).clone();
                // The loop is gone: the scanner ends.
                if sink.is_closed() || (wanted && sink.send(scan(&groups)).is_err()) {
                    return;
                }
            }
        });
    }

    /// A command for the terminals. A program that does not start says so with a message.
    fn term(&mut self, command: TermCmd) {
        let failed = |sink: &UnboundedSender<Msg>, n: usize, error: std::io::Error| drop(sink.send(Msg::TermFailed { n, error: error.to_string() }));
        match command {
            TermCmd::Open { n, command, env, id, prompt, root, size } => {
                let resume = Resume { id: &id, prompt: prompt.as_deref() };
                if let Err(error) = self.terms.open(n, (&command, &env), resume, &root, size) {
                    failed(&self.sink, n, error);
                }
            }
            TermCmd::OpenShell { i, root, shell, env, home, size } => {
                if let Err(error) = self.terms.open_shell(i, &root, (shell, &env), home.as_deref(), size) {
                    failed(&self.sink, crate::session::shell(i), error);
                }
            }
            TermCmd::Write { n, bytes } => self.terms.write(n, &bytes),
            TermCmd::Put { i, command, run } => self.terms.put(i, &command, run),
            TermCmd::Scroll { n, up } => self.terms.scroll(n, up),
            TermCmd::Size { n, size } => self.terms.size(n, size),
            TermCmd::StopAll => self.terms.stop_all(),
        }
    }

    /// Each tick of the loop: the log of the actions goes to its writer when it is due (TELEM-8).
    pub fn tick(&mut self) {
        self.telemetry.tick(std::time::Instant::now());
        if let Some(open) = self.player.news() {
            let _ = self.sink.send(Msg::MusicOutput(open));
        }
    }

    /// At the exit: the log of the actions is written (TELEM-9).
    pub fn finish(&mut self) {
        self.telemetry.finish();
    }

    /// Wakes the loop when a terminal printed: its screen is due.
    pub fn printed(&self) -> Arc<Notify> {
        self.terms.notify.clone()
    }

    /// The screens of the terminals that changed, as a message; none: no screen changed.
    pub fn screens(&mut self) -> Option<Msg> {
        Some(self.terms.screens()).filter(|snaps| !snaps.is_empty()).map(Msg::Screens)
    }

    /// What is new in the terminals since the last call, as a message; the loop asks at each
    /// tick.
    pub fn term_news(&mut self) -> Option<Msg> {
        self.terms.news().map(|news| Msg::Terms(Box::new(news)))
    }

    /// Wakes the loop when a service has messages.
    pub fn wake(&self) -> Arc<Notify> {
        self.wake.clone()
    }

    /// Gives a command to its service; the command back when no service takes it.
    pub fn take(&mut self, command: Cmd) -> Option<Cmd> {
        let command = match self.agent(command)? {
            Cmd::Term(term) => {
                self.term(term);
                return None;
            }
            Cmd::WatchProcs { wanted, groups } => {
                self.watch_procs(wanted, groups);
                return None;
            }
            Cmd::Record(event) => {
                self.telemetry.record(event);
                return None;
            }
            Cmd::Music(ask) => {
                self.player.ask(ask);
                return None;
            }
            other => other,
        };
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

/// One scan of the process tree, with the groups of `groups` that are still there.
pub fn scan(groups: &[u32]) -> Msg {
    let exist = groups.iter().copied().filter(|pgid| crate::procs::group_exists(*pgid)).collect();
    Msg::Procs { me: std::process::id(), procs: crate::procs::list(), exist }
}

#[cfg(test)]
#[path = "services_tests.rs"]
mod tests;
