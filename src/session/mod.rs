//! Claude Code sessions in terminals that zendo owns (docs/zendo/sessions.md, ADR 0005).
//!
//! Each of the five agent sessions can have one Claude Code process. zendo runs it in a pseudo
//! terminal (PTY) and keeps its screen in a terminal emulator in memory, so the process runs on
//! while the user is in zendo. The rest of zendo sees only this type: open, write, resize, stop, the
//! screen, and the state.

mod facts;
pub mod codex_hooks;
mod hooks;
mod messages;
mod transcript;
pub mod output;
pub mod keys;
pub mod mouse;
mod pty;
mod pty_io;
mod screen;
mod shells;
mod stops;
mod teller;
mod watch;

pub use facts::{Fact, News, Snap};
pub use messages::{Message, plain};
pub use pty::Cli;
pub use shells::{TERMINALS, shell};
#[cfg(test)]
pub(crate) use teller::Gate;
use watch::{Change, Seen};
use std::{io, mem};
use std::collections::BTreeMap;
use std::sync::mpsc::{Receiver, Sender};
use tokio::sync::Notify;

/// A change that a terminal told, with its id.
type Told = (teller::Id, Change);

use crate::core::app::SESSIONS;
use std::path::Path;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

/// The command line of the agent: the program and the arguments before the session ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    /// Claude Code: it gets the options of Claude Code, the hooks and the MCP server of the zendo
    /// session. Another tool gets none of them (CODEXCLI-2).
    pub claude: bool,
    /// Codex: whether it gets the hooks of zendo in this run (CODEXCLI-5); none: not Codex.
    pub codex: Option<bool>,
}

/// What a Claude Code session resumes: the session ID, and the first prompt, if any (HANDOFF-5).
#[derive(Clone, Copy, Debug)]
pub struct Resume<'a> {
    pub id: &'a str,
    pub prompt: Option<&'a str>,
}

/// The state of a running Claude Code session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Works,
    /// Waits for an answer or a permission of the user.
    Waits,
    /// The turn ended.
    Idle,
}

impl State {
    pub fn word(self) -> &'static str {
        match self {
            State::Works => "works",
            State::Waits => "waits",
            State::Idle => "idle",
        }
    }
}

/// The time to quit again after the question (SESSIONS-19).
pub const QUIT_AGAIN: Duration = Duration::from_secs(5);

/// The slots of the terminals: the Claude Code sessions of the five agent sessions, then the
/// shells of the five terminals (docs/zendo/terminal/terminal.md): slot `n` of a terminal is
/// `shell(i)`.
pub const SLOTS: usize = SESSIONS + TERMINALS + FORK_SLOTS;

/// The slots of the terminals of the forks, after the terminals (FORK-20).
pub const FORK_SLOTS: usize = 25;

/// Slot `n` holds Claude Code or Codex: of an agent session or of a fork; else a shell.
pub fn agent(n: usize) -> bool {
    !(SESSIONS..SESSIONS + TERMINALS).contains(&n)
}

/// The processes of the terminals: a service of the runtime (ADR 0028). The model has what is
/// known of them (`app::Terminals`).
pub struct Sessions {
    /// Wakes the terminal loop when a session prints.
    pub notify: Arc<Notify>,
    /// Wakes the loop when a terminal told a change (ASYNC-1).
    pub changed: Arc<Notify>,
    /// Where the threads of the terminals send their changes, and the changes, keyed by terminal.
    to: Sender<Told>,
    changes: Receiver<Told>,
    /// The id of the next terminal.
    next: teller::Id,
    /// What the threads of the terminals told last.
    seen: Vec<Option<Seen>>,
    /// The programs that a stop asked to end: the end of the exit waits for them (S81-53).
    stopped: Vec<stops::Stopped>,
    slots: Vec<Option<Cli>>,
    /// Text for a shell when its prompt is ready, and whether `enter` runs it.
    pending: Vec<Option<(String, bool)>>,
    /// The time of the output that the last snapshot of each slot shows; none: a snapshot is due.
    snapped: Vec<Option<Instant>>,
    /// The facts that the service told last.
    told: Vec<Option<Fact>>,
    /// The slots whose screen the model listens to: the service makes snapshots of them only.
    watched: Vec<bool>,
}

impl Default for Sessions {
    fn default() -> Self {
        fn none<T>() -> Vec<Option<T>> {
            (0..SLOTS).map(|_| None).collect()
        }
        let (to, changes) = mpsc::channel();
        Sessions { notify: Arc::default(), changed: Arc::default(), to, changes, next: 0, seen: none(), stopped: Vec::new(), slots: none(), pending: none(), snapped: none(), told: none(), watched: vec![false; SLOTS] }
    }
}

impl Sessions {
    fn cli(&self, n: usize) -> Option<&Cli> {
        self.slots.get(n).and_then(Option::as_ref)
    }

    pub fn running(&self, n: usize) -> bool {
        self.cli(n).is_some()
    }

    /// The text on the screen of session `n`.
    pub fn text(&self, n: usize) -> String {
        self.cli(n).map(|c| c.with_screen(|s| s.contents())).unwrap_or_default()
    }

    /// The text that the program of slot `n` printed, with the lines that left its screen.
    pub fn printed(&self, n: usize) -> String {
        self.cli(n).map(Cli::printed).unwrap_or_default()
    }

    /// Start the Claude Code session of slot `n` with its session ID, if it does not run: of an agent
    /// session, or of the fork with the zendo session id `zid` (FORK-20).
    pub fn open(&mut self, (n, zid): (usize, usize), cmd: (&Command, &BTreeMap<String, String>), resume: Resume, root: &Path, size: (u16, u16)) -> io::Result<()> {
        if self.running(n) {
            return Ok(());
        }
        let dir = root.join(".zendo").join("sessions");
        let cli = Cli::spawn(cmd, resume, (root, &dir), (n, zid), size, self.wakes())?;
        self.took(n, cli);
        Ok(())
    }

    /// The wakes of a new terminal: its screen, and its changes with an id of its own.
    fn wakes(&mut self) -> (Arc<Notify>, teller::Tell) {
        self.next += 1;
        (self.notify.clone(), teller::Tell { id: self.next, to: self.to.clone(), wake: self.changed.clone() })
    }

    /// Slot `n` has the new terminal `cli`.
    fn took(&mut self, n: usize, cli: Cli) {
        cli.watch(self.watched[n]);
        self.slots[n] = Some(cli);
        self.snapped[n] = None;
        self.seen[n] = Some(Seen::start(!agent(n)));
    }

    /// Input for session `n`: keys, paste. `enter` in a shell starts a command (TERM-27).
    pub fn write(&self, n: usize, bytes: &[u8]) {
        if let Some(c) = self.cli(n) {
            if !agent(n) && bytes.contains(&b'\r') {
                let line = c.with_screen(|s| s.contents_between(s.cursor_position().0, 0, s.cursor_position().0, s.size().1.get()));
                c.with_recorder(|r| r.enter(&line));
            }
            c.write(bytes);
        }
    }

    /// Scroll the screen of session `n` back (`up`) or forward through the lines that left it.
    pub fn scroll(&mut self, n: usize, up: bool) {
        if let Some(c) = self.cli(n) {
            c.scroll(up);
            self.redraw(n);
        }
    }

    /// Give the screen of slot `n` the size `size`: rows, columns (SESSIONS-16, TERM-40).
    pub fn size(&mut self, n: usize, size: (u16, u16)) {
        if let Some(c) = self.cli(n) {
            c.resize(size);
            self.redraw(n);
        }
    }

    /// The screen of slot `n` changed without output of its program: a snapshot is due.
    fn redraw(&mut self, n: usize) {
        self.snapped[n] = None;
        self.notify.notify_one();
    }

    /// The model listens to the screen of slot `n`, or no more. A new listener gets a snapshot
    /// at once.
    pub fn watch(&mut self, n: usize, on: bool) {
        if let Some(c) = self.cli(n) {
            c.watch(on);
        }
        if n < SLOTS && mem::replace(&mut self.watched[n], on) != on && on {
            self.redraw(n);
        }
    }

    /// Paste `text` into the program of slot `n`, bracketed where the program asks for it now.
    /// `soft`: without bracketed paste, a new line goes as alt-enter, so that it does not send
    /// the text. `submit`: press enter after it.
    pub fn paste(&self, n: usize, text: &str, soft: bool, submit: bool) {
        let Some(c) = self.cli(n) else { return };
        let bracketed = c.with_screen(|s| s.bracketed_paste());
        let body = if soft && !bracketed { text.replace('\n', "\x1b\r") } else { text.to_string() };
        self.write(n, &keys::paste(&body, bracketed));
        if submit {
            self.write(n, b"\r");
        }
    }

    /// The snapshots of the watched screens that changed since the last call.
    pub fn screens(&mut self) -> Vec<(usize, Snap)> {
        let due = |(n, c): (usize, &Cli)| (self.watched[n] && self.snapped[n] != Some(c.last_output())).then(|| (n, c.last_output(), c.with_screen(Snap::of)));
        let new: Vec<(usize, Instant, Snap)> = self.slots.iter().enumerate().filter_map(|(n, c)| c.as_ref().map(|c| (n, c))).filter_map(due).collect();
        new.into_iter().map(|(n, at, snap)| {
            self.snapped[n] = Some(at);
            (n, snap)
        }).collect()
    }

    /// What the model does not know yet: the facts of the slots, the programs that ended, the
    /// turns that ended, the messages of Claude Code, as the terminals told them. None: nothing
    /// is new. A change of a terminal that is gone changes nothing.
    pub fn news(&mut self) -> Option<News> {
        let mut news = News::default();
        while let Ok((id, change)) = self.changes.try_recv() {
            let Some(n) = self.slots.iter().position(|c| c.as_ref().is_some_and(|c| c.id() == id)) else { continue };
            match change {
                Change::Seen(seen) => self.seen[n] = Some(seen),
                Change::Finished => news.finished.push(n),
                Change::Ready => self.write_pending(n),
                Change::Messages(messages) => news.messages.extend(messages.into_iter().map(|m| (n, m))),
                Change::Ended => {
                    (self.slots[n], self.pending[n], self.seen[n]) = (None, None, None);
                    news.ended.push(n);
                }
            }
        }
        let facts: Vec<Option<Fact>> = (0..SLOTS).map(|n| self.fact(n)).collect();
        let same = facts == self.told && news.ended.is_empty() && news.finished.is_empty() && news.messages.is_empty();
        (!same).then(|| {
            self.told.clone_from(&facts);
            News { facts, ..news }
        })
    }

    /// The facts of the slots as they are now, also when nothing is new: the quit asked. A shell
    /// tells whether it runs a command from a look at its terminal now, not from the last look of
    /// its thread, so a command that the shell started before the ask counts, as its group holds
    /// the terminal, but a line typed a moment before may not have started yet (TERM-18). The next
    /// news tells the facts of the thread again where they differ, also the older fact of a thread
    /// that did not look since the command started: the quit decides with this answer, not with
    /// that news (`Said::QuitReady` of the terminals).
    pub fn tell(&mut self) -> News {
        let news = self.news().unwrap_or_default();
        self.told = (0..SLOTS).map(|n| self.fresh(n)).collect();
        News { facts: self.told.clone(), ..news }
    }

    /// The facts of slot `n`, with whether its shell runs a command now.
    fn fresh(&self, n: usize) -> Option<Fact> {
        Some(with_look(self.fact(n)?, self.cli(n)?.busy_now()))
    }

    fn fact(&self, n: usize) -> Option<Fact> {
        let (c, seen) = (self.cli(n)?, self.seen[n].clone()?);
        let pending = self.pending[n].as_ref().map(|(text, _)| text.clone());
        Some(Fact { state: seen.state, pid: c.pid(), busy: seen.busy, pending, result: seen.result })
    }

    /// The gate of the looks at the terminal of slot `n`: while a test holds it, no look runs.
    #[cfg(test)]
    pub(crate) fn looks_gate(&self, n: usize) -> Option<Gate> {
        self.cli(n).map(Cli::gate)
    }
}

/// The fact `fact` of a shell after a look `busy` at its terminal: a shell that runs a command
/// works, a free one is idle. Where the look tells nothing (`None`), the fact stays as the thread of
/// the terminal saw it (TERM-18, FAIL-1).
fn with_look(fact: Fact, busy: Option<bool>) -> Fact {
    match busy {
        Some(busy) => Fact { state: if busy { State::Works } else { State::Idle }, busy, ..fact },
        None => fact,
    }
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod keys_tests;

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
