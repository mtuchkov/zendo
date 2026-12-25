//! The services of the runtime: workers that live as long as the program, take commands and
//! send messages when they have something: the find worker (ADR 0017), the process of the
//! agent (ADR 0010) and the journal worker of the board (ADR 0021). Each service sends the
//! answers of its owner through a sink of that owner, which wraps them once into the message of
//! the root (COMP-6, ADR 0043).
use crate::core::shared::agent::Launch;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use zendo_core::core::shared::session::TermNews;

use tokio::sync::Notify;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use super::platform::sink::Sink;
use crate::agent::AgentHandle;
use crate::core::app::{Cmd, Msg, SafeCmd};
use crate::core::codenav;
use crate::core::codenav::LspCmd;
use crate::core::media::{self, music as core_music};
use crate::core::shared::agent::Event;
use crate::core::shared::find_io::{self, WorkerCmd};
use crate::core::{agent as core_agent, app, docs};
use crate::runtime::agent::board_worker::JournalWorker;
use crate::runtime::codenav::lsp_servers::Servers;
use crate::runtime::docs::find as docs_find;
use crate::runtime::docs::find::Worker;
use crate::runtime::media::music::Speaker;
use crate::runtime::media::perform_music;
use crate::runtime::screen::copy_worker::Copying;
#[cfg(test)]
use crate::session::Gate;
use crate::session::{Resume, Sessions};
use crate::text::terminal::shell as shell_slot;
use crate::{agent as crate_agent, telemetry};
use std::{fs, io};
use zendo_core::core::shared::session::TermCmd;

pub struct Services {
    /// The queue of the loop: a service sends into it through the sink of the owner of its
    /// answers.
    queue: UnboundedSender<Msg>,
    /// The find worker has messages: the loop wakes and takes them.
    wake: Arc<Notify>,
    /// The worker of the find panel, started with its first command, and its walk of the files.
    finder: Option<Worker>,
    pub(in crate::runtime) walk: docs_find::Walk,
    /// The process of the agent, while one was started.
    agent: Option<AgentHandle>,
    /// The journal worker of the message board, started with its first ask.
    journal: Option<JournalWorker>,
    /// The copies to the clipboard of the system, in their order (PANES-69).
    pub(in crate::runtime) copying: Copying,
    /// The Claude Code sessions and the shells in their terminals.
    terms: Sessions,
    /// The log of the actions of the user; off until the start of the program turns it on
    /// (USAGE-1, TELEM-12).
    pub telemetry: telemetry::Telemetry,
    /// The speaker of the lofi music, with its audio thread.
    speaker: Speaker,
    /// The language servers of the checkouts (ADR 0037).
    servers: Servers,
    /// The folder of the locks of the reads of the settings (FIND-57).
    locks: PathBuf,
}

impl Services {
    /// The services of a run whose reads of the settings take the locks of `locks`.
    pub fn new(queue: UnboundedSender<Msg>, locks: PathBuf) -> Self {
        // The speaker tells the core each change of its output by itself (LOFI-3, ASYNC-1).
        let told = Sink::new(&queue);
        let speaker = Speaker::telling(Arc::new(move |open| {
            told.send(core_music::Msg::Output(open));
        }));
        // The terminals tell their changes with the wake of the services (ASYNC-1).
        let terms = Sessions::default();
        let servers = Servers::new(Sink::new(&queue));
        let copying = Copying::new(Sink::new(&queue));
        Self {
            queue,
            wake: terms.changed.clone(),
            finder: None,
            walk: docs_find::walk,
            agent: None,
            journal: None,
            copying,
            terms,
            telemetry: Default::default(),
            speaker,
            servers,
            locks,
        }
    }

    /// An agent process that runs: its commands go to it, and its events come as messages.
    pub fn adopt_agent(&mut self, handle: AgentHandle, mut events: UnboundedReceiver<Event>) {
        self.agent = Some(handle);
        let sink: Sink<Event> = Sink::new(&self.queue);
        tokio::spawn(async move {
            while let Some(event) = events.recv().await {
                if !sink.send(event) {
                    break;
                }
            }
        });
    }

    /// The agent process stops: its commands end, and its exit comes as its last message. A step
    /// of the test driver only: the program ends the agent only for a command of the core.
    pub(in crate::runtime) fn stop_agent(&mut self) {
        self.agent = None;
    }

    /// The start of the agent and the commands for it, which the link asks for (ADR 0010).
    fn agent(&mut self, command: Cmd) -> Option<Cmd> {
        let Cmd::Agent(ask) = command else {
            return Some(command);
        };
        if let Some(launch) = ask.launch() {
            let Launch {
                command,
                env,
                root,
                log,
            } = launch.clone();
            // The folder of the log is a folder of zendo itself.
            let _ = log.parent().map(fs::create_dir_all);
            let (handle, events) = crate_agent::spawn(command, env, root, Some(log));
            self.adopt_agent(handle, events);
            return None;
        }
        let cmd = match ask.into_agent() {
            Ok(cmd) => cmd,
            Err(ask) => return Some(Cmd::Agent(*ask)),
        };
        if let Some(agent) = &self.agent {
            agent.send(cmd);
        }
        None
    }

    /// A command for the terminals. A program that does not start says so with the news of the
    /// terminals.
    fn term(&mut self, command: TermCmd) {
        let told: Sink<TermNews> = Sink::new(&self.queue);
        let failed = |n: usize, error: io::Error| {
            told.send(TermNews::Failed {
                n,
                error: error.to_string(),
            });
        };
        match command {
            TermCmd::Open {
                n,
                zid,
                command,
                env,
                id,
                prompt,
                root,
                size,
            } => {
                let resume = Resume {
                    id: &id,
                    prompt: prompt.as_deref(),
                };
                if let Err(error) = self
                    .terms
                    .open((n, zid), (&command, &env), resume, &root, size)
                {
                    failed(n, error);
                }
            }
            TermCmd::OpenShell {
                i,
                root,
                shell,
                env,
                home,
                size,
            } => {
                if let Err(error) =
                    self.terms
                        .open_shell(i, &root, (shell, &env), home.as_deref(), size)
                {
                    failed(shell_slot(i), error);
                }
            }
            TermCmd::Write { n, bytes } => self.terms.write(n, &bytes),
            TermCmd::Paste {
                n,
                text,
                soft,
                submit,
            } => self.terms.paste(n, &text, soft, submit),
            TermCmd::Put { i, command, run } => self.terms.put(i, &command, run),
            TermCmd::Scroll { n, up } => self.terms.scroll(n, up),
            TermCmd::Size { n, size } => self.terms.size(n, size),
            TermCmd::Tell { ticket } => {
                told.send(self.tell_terms(ticket));
            }
            TermCmd::StopAll => self.terms.stop_all(),
        }
    }

    /// At the time `now`, when the loop wakes for it (`Executor::due`): the log of the actions
    /// goes to its writer when it is due (TELEM-8).
    pub fn tick(&mut self, now: Instant) {
        self.telemetry.tick(now);
    }

    /// At the exit: the programs of the terminals end by `until`, the end of the limit of the
    /// exit (S81-53), the log of the actions is written (TELEM-9), and then the asks of the
    /// board are done (BOARD-22): the journal worker goes on beside the telemetry, and a lock of
    /// the journal that a peer holds does not take the time of its last write. An ask of the
    /// board that still runs at the limit is what the exit gives up (WRITE-7).
    pub fn finish(&mut self, until: Instant) -> Option<&'static str> {
        self.terms.finish(until);
        // The language servers get their stop and take no time of the exit.
        self.servers.finish();
        self.telemetry.finish_until(until);
        let board = self
            .journal
            .as_mut()
            .is_some_and(|journal| !journal.finish(until));
        board.then_some("a command")
    }

    /// The text on the screen of the terminal in slot `n` as it is now in the service: for a
    /// test, which asks what the program did, also while its screen does not show.
    pub fn terminal_text(&self, n: usize) -> String {
        self.terms.text(n)
    }

    /// The text that the program of the terminal in slot `n` printed, with the lines that left its
    /// screen: for a test that waits for a line that the program prints once.
    pub fn terminal_printed(&self, n: usize) -> String {
        self.terms.printed(n)
    }

    /// Wakes the loop when a terminal printed: its screen is due.
    pub fn printed(&self) -> Arc<Notify> {
        self.terms.notify.clone()
    }

    /// The screens of the terminals that changed, as the news of the terminals; none: no screen
    /// changed.
    pub fn screens(&mut self) -> Option<TermNews> {
        Some(self.terms.screens())
            .filter(|snaps| !snaps.is_empty())
            .map(TermNews::Screens)
    }

    /// The facts of the terminals as they are now, as the answer to `TermCmd::Tell` with its
    /// `ticket`.
    pub fn tell_terms(&mut self, ticket: u64) -> TermNews {
        let news = Box::new(self.terms.tell());
        TermNews::Told { ticket, news }
    }

    /// The gate of the looks at the terminal of slot `n`: while a test holds it, no look runs.
    #[cfg(test)]
    pub(crate) fn looks_gate(&self, n: usize) -> Option<Gate> {
        self.terms.looks_gate(n)
    }

    /// What is new in the terminals since the last call, as the news of the terminals: the
    /// terminals tell it with the wake of the services, and the driver of the tests asks for it.
    pub fn term_news(&mut self) -> Option<TermNews> {
        self.terms
            .news()
            .map(|news| TermNews::Terms(Box::new(news)))
    }

    /// Wakes the loop when a service has messages.
    pub fn wake(&self) -> Arc<Notify> {
        self.wake.clone()
    }

    /// Gives a command to its service; the command back when no service takes it.
    pub fn take(&mut self, command: Cmd) -> Option<Cmd> {
        let command = match self.agent(command)? {
            Cmd::Agent(core_agent::Cmd::Term(term)) => {
                self.term(term);
                return None;
            }
            // The writer of the telemetry owns the write of the event (TELEM-5, TELEM-11).
            Cmd::Safe(SafeCmd::Record(event)) => {
                self.telemetry.record(event);
                return None;
            }
            Cmd::Sound(media::Cmd::Music(ask)) => {
                perform_music::music(&mut self.speaker, ask);
                return None;
            }
            // The worker of the copies takes them in their order, off the lane (PANES-69).
            Cmd::Copies(ask) => return self.copying.take(ask),
            Cmd::Code(codenav::Cmd::Lsp(LspCmd::Send(run, command))) => {
                self.servers.send(&run, command);
                return None;
            }
            Cmd::Agent(core_agent::Cmd::Board(ask)) => {
                let queue = &self.queue;
                self.journal
                    .get_or_insert_with(|| JournalWorker::start(Sink::new(queue)))
                    .ask(ask);
                return None;
            }
            other => other,
        };
        let Cmd::Docs(docs::Cmd::Find(find_io::Cmd::Worker(find))) = command else {
            return Some(command);
        };
        let (wake, walk) = (self.wake.clone(), self.walk);
        let finder = self.finder.get_or_insert_with(|| Worker::start(wake, walk));
        match find {
            WorkerCmd::Walk {
                roots,
                notes,
                plugins,
                config,
                layers,
                open,
            } => finder.walk(
                (roots, notes, plugins, open),
                Some(docs_find::Settings {
                    locks: self.locks.clone(),
                    config,
                    layers,
                }),
            ),
            WorkerCmd::Search { seq, ask, dir } => finder.search(seq, ask, dir),
            WorkerCmd::More {
                seq,
                view,
                want,
                fill,
                place,
            } => finder.more(seq, view, want, fill, place),
            WorkerCmd::Halt { fill } => finder.halt(fill),
            WorkerCmd::Stop { seq } => finder.stop(seq),
            WorkerCmd::Close { seq } => finder.close(seq),
        }
        None
    }

    /// The language servers follow the subscriptions `wanted` of the core (SUB-2).
    pub fn servers(&mut self, wanted: &[app::Sub]) {
        self.servers.sync(wanted);
    }

    /// The version of zendo that the language servers hear at their start (ADR 0049).
    pub fn set_version(&mut self, version: &'static str) {
        self.servers.version = version;
    }

    /// What the services have now, without a wait: the news of the find panel, which its worker
    /// sent, and the news of the terminals (COMP-6).
    pub fn poll(&mut self) -> (Vec<find_io::News>, Option<TermNews>) {
        let found = self.finder.iter().flat_map(Worker::poll);
        (found.map(find_io::News::Found).collect(), self.term_news())
    }

    /// The next news of the find panel, after a wait of at most `timeout`: for a test.
    pub fn wait(&mut self, timeout: Duration) -> Option<find_io::News> {
        let finder = self.finder.as_ref()?;
        finder.wait(timeout).map(find_io::News::Found)
    }
}

/// The service starts and stops the source of a screen (SUB-2).
impl super::platform::sources::Ptys for Services {
    fn start(&mut self, n: usize) {
        self.terms.watch(n, true);
    }

    fn stop(&mut self, n: usize) {
        self.terms.watch(n, false);
    }
}

#[cfg(test)]
#[path = "services_tests.rs"]
mod tests;
