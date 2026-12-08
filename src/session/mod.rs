//! Claude Code sessions in terminals that zendo owns (docs/zendo/sessions.md, ADR 0005).
//!
//! Each of the five agent sessions can have one Claude Code process. zendo runs it in a pseudo
//! terminal (PTY) and keeps its screen in a terminal emulator in memory, so the process runs on
//! while the user is in zendo. The rest of zendo sees only this type: open, write, resize, stop, the
//! screen, and the state.

mod facts;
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

pub use facts::{Fact, News, Snap};
pub use messages::{Message, plain};
pub use pty::Cli;
pub use shells::{TERMINALS, shell};

use crate::core::app::SESSIONS;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The command line of the agent: the program and the arguments before the session ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub program: String,
    pub args: Vec<String>,
    /// Claude Code: it gets the options of Claude Code, the hooks and the MCP server of the zendo
    /// session. Another tool gets none of them (CODEXCLI-2).
    pub claude: bool,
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
pub const SLOTS: usize = SESSIONS + TERMINALS;

/// The processes of the terminals: a service of the runtime (ADR 0028). The model has what is
/// known of them (`app::Terminals`).
pub struct Sessions {
    /// Wakes the terminal loop when a session prints.
    pub notify: Arc<tokio::sync::Notify>,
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
        Sessions { notify: Arc::default(), slots: none(), pending: none(), snapped: none(), told: none(), watched: vec![false; SLOTS] }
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

    /// Start the Claude Code session of agent session `n` with its session ID, if it does not run.
    pub fn open(&mut self, n: usize, cmd: (&Command, &std::collections::BTreeMap<String, String>), resume: Resume, root: &Path, size: (u16, u16)) -> std::io::Result<()> {
        if self.running(n) {
            return Ok(());
        }
        let dir = root.join(".zendo").join("sessions");
        let cli = Cli::spawn(cmd, resume, root, &dir, n, size, self.notify.clone())?;
        cli.watch(self.watched[n]);
        self.slots[n] = Some(cli);
        self.snapped[n] = None;
        Ok(())
    }

    /// Input for session `n`: keys, paste. `enter` in a shell starts a command (TERM-27).
    pub fn write(&self, n: usize, bytes: &[u8]) {
        if let Some(c) = self.cli(n) {
            if n >= SESSIONS && bytes.contains(&b'\r') {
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
        if n < SLOTS && std::mem::replace(&mut self.watched[n], on) != on && on {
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
    /// turns that ended, the messages of Claude Code. None: nothing is new.
    pub fn news(&mut self) -> Option<News> {
        let ended = self.tick();
        let (messages, finished) = (self.messages(), self.finished());
        let facts: Vec<Option<Fact>> = (0..SLOTS).map(|n| self.fact(n)).collect();
        let same = facts == self.told && ended.is_empty() && finished.is_empty() && messages.is_empty();
        (!same).then(|| {
            self.told.clone_from(&facts);
            News { facts, ended, finished, messages }
        })
    }

    /// The facts of the slots as they are now, also when nothing is new: the quit asked.
    pub fn tell(&mut self) -> News {
        let news = self.news().unwrap_or_default();
        News { facts: self.told.clone(), ..news }
    }

    fn fact(&self, n: usize) -> Option<Fact> {
        let c = self.cli(n)?;
        let shell = n >= SESSIONS;
        let pending = self.pending[n].as_ref().map(|(text, _)| text.clone());
        Some(Fact { state: c.state(), pid: c.pid(), busy: shell && c.busy(), pending, result: shell.then(|| c.with_recorder(|r| r.result())).flatten() })
    }

    /// Read the states, and take the sessions that ended: their numbers.
    fn tick(&mut self) -> Vec<usize> {
        let ended: Vec<usize> = self.slots.iter_mut().enumerate().filter_map(|(n, s)| s.as_mut().is_some_and(Cli::ended).then_some(n)).collect();
        for n in &ended {
            self.slots[*n] = None;
            self.pending[*n] = None;
        }
        self.slots.iter_mut().flatten().for_each(Cli::read_state);
        self.free_shells();
        self.write_pending();
        ended
    }

    /// The prompts and answers of each Claude Code session since the last call (CLIMSG-1).
    fn messages(&mut self) -> Vec<(usize, Message)> {
        self.slots[..SESSIONS].iter_mut().enumerate().filter_map(|(n, s)| s.as_mut().map(|c| (n, c))).flat_map(|(n, c)| c.messages().into_iter().map(move |m| (n, m))).collect()
    }

    /// The sessions whose turn or command ended since the last call (ATTN-1).
    fn finished(&mut self) -> Vec<usize> {
        self.slots.iter_mut().enumerate().filter_map(|(n, s)| s.as_mut().is_some_and(Cli::finished).then_some(n)).collect()
    }

    /// Stop each session.
    pub fn stop_all(&mut self) {
        self.slots.iter_mut().filter_map(Option::take).for_each(Cli::stop);
    }
}

impl Drop for Sessions {
    fn drop(&mut self) {
        self.stop_all();
    }
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod keys_tests;

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
