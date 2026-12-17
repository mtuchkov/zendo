//! What the model knows of the terminals: the Claude Code sessions of the agent sessions and
//! the shells (docs/zendo/sessions.md, docs/zendo/terminal/terminal.md). The processes are a
//! service of the runtime; the model asks it with commands, and keeps the facts and the
//! snapshots of the screens that come as messages (MODEL-2, MODEL-5, ADR 0028).
use super::TermCmd;
use crate::core::shared::SESSIONS;
use crate::core::shared::session::{Command, Fact, Message, News, Snap, State};
use crate::core::shared::session::{FORK_SLOTS, SLOTS, TERMINALS, agent};
use crate::text::terminal::shell;
use std::path::{Path, PathBuf};
use std::time::Instant;
use std::mem;
use std::collections::BTreeMap;

/// A terminal that runs, as far as the model knows.
#[derive(Clone, Debug)]
pub(super) struct Slot {
    fact: Fact,
    screen: Option<Snap>,
}

/// The ask of the quit for the facts of the terminals at this moment (TERM-18, TICKET-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum QuitAsk {
    /// No quit asks.
    Idle,
    /// The quit asked, and the answer has not come.
    Waits,
    /// The answer came: the count of the programs that ran at it, with which the quit decides.
    Told(usize),
}

pub struct Terminals {
    /// The command line; `None`: the one of the agent profile.
    command: Option<Command>,
    /// The session on the full screen, if the session view is open.
    pub(in crate::core::terms_io) view: Option<usize>,
    /// The terminal in the chat pane, in place of the transcript (TERM-37).
    pub(in crate::core::terms_io) pane: Option<usize>,
    /// The session whose program got the press of a mouse button: it gets the release too.
    pub(in crate::core::terms_io) pressed: Option<(usize, (u16, u16, u16, u16))>,
    /// When zendo asked whether to stop the sessions on quit.
    pub(in crate::core::terms_io) quit_asked: Option<Instant>,
    /// The shell of the terminals; `None`: `$SHELL`, else `/bin/sh`.
    shell: Option<String>,
    /// The home directory of the shells; `None`: the one of the user.
    home: Option<PathBuf>,
    /// The variables of the agents over the environment of zendo (ENV-1).
    env: BTreeMap<String, String>,
    /// The same for the shell of a terminal: without the system CA of the agents (ENV-5).
    shell_env: BTreeMap<String, String>,
    /// The terminals that the user viewed, the last one first (TERM-24).
    viewed: Vec<usize>,
    pub(super) slots: Vec<Option<Slot>>,
    /// The zendo session id of the fork of each fork slot (FORK-20).
    forks: Vec<Option<usize>>,
    /// The size of the screen of a session: rows, columns.
    size: (u16, u16),
    /// The size of a terminal in the chat pane.
    pane_size: (u16, u16),
    /// The size that the model asked for each slot.
    sizes: Vec<(u16, u16)>,
    /// What the service told and the model has not handled: the programs that ended, the turns
    /// that ended, the messages of Claude Code.
    ended: Vec<usize>,
    finished: Vec<usize>,
    messages: Vec<(usize, Message)>,
    /// Where the ask of the quit for the facts of this moment is.
    pub(super) quit_ask: QuitAsk,
    /// The ticket of the last ask of the quit: only its answer counts (TICKET-1).
    pub(super) asked: u64,
    /// For the spinners.
    born: Option<Instant>,
}

impl Default for Terminals {
    fn default() -> Self {
        let size = (23, 80);
        Terminals {
            command: None,
            view: None,
            pane: None,
            pressed: None,
            quit_asked: None,
            shell: None,
            home: None,
            env: Default::default(),
            shell_env: Default::default(),
            viewed: Vec::new(),
            slots: (0..SLOTS).map(|_| None).collect(),
            forks: vec![None; FORK_SLOTS],
            size,
            pane_size: size,
            sizes: vec![size; SLOTS],
            ended: Vec::new(),
            finished: Vec::new(),
            messages: Vec::new(),
            quit_ask: QuitAsk::Idle,
            asked: 0,
            born: None,
        }
    }
}

impl Terminals {
    fn slot(&self, n: usize) -> Option<&Slot> {
        self.slots.get(n).and_then(Option::as_ref)
    }

    /// The time when zendo started, for the spinners (VIEW-8).
    pub fn born(&self) -> Option<Instant> {
        self.born
    }

    /// zendo started at `at`.
    /// The terminals of a run that started at `at`, with the variables of the agents for a Claude
    /// Code session (`env`) and for a shell (`shell_env`; ENV-1, ENV-5).
    pub fn of_run(at: Instant, env: BTreeMap<String, String>, shell_env: BTreeMap<String, String>) -> Self {
        Terminals { born: Some(at), env, shell_env, ..Default::default() }
    }


    pub fn running(&self, n: usize) -> bool {
        self.slot(n).is_some()
    }

    /// The Claude Code sessions that run, and the terminals that run a command.
    pub fn count(&self) -> usize {
        self.slots.iter().enumerate().filter(|(n, s)| s.as_ref().is_some_and(|slot| agent(*n) || slot.fact.busy)).count()
    }

    pub fn state(&self, n: usize) -> Option<State> {
        self.slot(n).map(|slot| slot.fact.state)
    }

    pub fn pid(&self, n: usize) -> Option<u32> {
        self.slot(n).and_then(|slot| slot.fact.pid)
    }

    /// The text on the screen of session `n`, as the last snapshot has it.
    pub fn text(&self, n: usize) -> String {
        self.with_screen(n, |s| s.contents()).unwrap_or_default()
    }

    /// Run `f` with the screen of session `n`, as the last snapshot has it.
    pub fn with_screen<T>(&self, n: usize, f: impl FnOnce(&vt100::Screen) -> T) -> Option<T> {
        self.slot(n)?.screen.as_ref().map(|snap| f(&snap.screen))
    }

    /// The program of session `n` is on the alternate screen (TERM-44).
    pub fn alternate(&self, n: usize) -> bool {
        self.slot(n).and_then(|slot| slot.screen.as_ref()).is_some_and(|snap| snap.alternate)
    }

    /// The model counts slot `n` as running from now on; the service tells its facts later.
    fn started(&mut self, n: usize, state: State, size: (u16, u16)) {
        self.slots[n] = Some(Slot { fact: Fact { state, pid: None, busy: false, pending: None, result: None }, screen: None });
        self.sizes[n] = size;
    }

    /// Start the Claude Code session of agent session `n` with the session ID `id` and the
    /// first prompt `prompt`, if it does not run (HANDOFF-5).
    pub(in crate::core::terms_io) fn open(&mut self, n: usize, command: &Command, id: &str, prompt: Option<&str>, root: &Path, asks: &mut Vec<TermCmd>) {
        if self.running(n) {
            return;
        }
        self.started(n, State::Works, self.size);
        asks.push(TermCmd::Open { n, zid: self.zendo_id(n), command: command.clone(), env: self.env.clone(), id: id.to_string(), prompt: prompt.map(str::to_string), root: root.to_path_buf(), size: self.size });
    }

    /// Start terminal `i` in `root`, if its shell does not run (TERM-12).
    pub(in crate::core::terms_io) fn open_shell(&mut self, i: usize, root: &Path, asks: &mut Vec<TermCmd>) {
        if self.running(shell(i)) {
            return;
        }
        self.started(shell(i), State::Idle, self.pane_size);
        asks.push(TermCmd::OpenShell { i, root: root.to_path_buf(), shell: self.shell.clone(), env: self.shell_env.clone(), home: self.home.clone(), size: self.pane_size });
    }

    /// The program of slot `n` did not start.
    pub(in crate::core::terms_io) fn failed(&mut self, n: usize) {
        self.slots[n] = None;
        self.close_ended();
    }

    /// Input for session `n`: keys, paste.
    pub(in crate::core::terms_io) fn write(&mut self, n: usize, bytes: &[u8], asks: &mut Vec<TermCmd>) {
        if self.running(n) {
            asks.push(TermCmd::Write { n, bytes: bytes.to_vec() });
        }
    }

    /// Paste `text` into the program of session `n`. The service brackets the paste where the
    /// program asks for it at that moment. `soft`: else a new line goes as alt-enter and does
    /// not send the text. `submit`: press enter after it.
    pub(in crate::core::terms_io) fn paste(&mut self, n: usize, text: &str, soft: bool, submit: bool, asks: &mut Vec<TermCmd>) {
        if self.running(n) {
            asks.push(TermCmd::Paste { n, text: text.to_string(), soft, submit });
        }
    }

    /// The slots whose screen shows: the full screen and the chat pane (SUB-1).
    pub fn shown(&self) -> impl Iterator<Item = usize> + '_ {
        let both = [self.view, self.pane.filter(|pane| self.view != Some(*pane))];
        both.into_iter().flatten().filter(|n| self.running(*n))
    }

    /// Scroll the screen of session `n` back (`up`) or forward through the lines that left it.
    pub(in crate::core::terms_io) fn scroll(&mut self, n: usize, up: bool, asks: &mut Vec<TermCmd>) {
        if self.running(n) {
            asks.push(TermCmd::Scroll { n, up });
        }
    }

    /// The terminal in the chat pane, unless it is on the full screen.
    fn in_pane(&self) -> Option<usize> {
        self.pane.filter(|p| self.view != Some(*p))
    }

    /// The size of the screen of each session that is not in the chat pane (SESSIONS-16, TERM-40).
    pub(in crate::core::terms_io) fn resize(&mut self, rows: u16, cols: u16, asks: &mut Vec<TermCmd>) {
        self.size = (rows.max(2), cols.max(10));
        let pane = self.in_pane();
        (0..SLOTS).filter(|n| Some(*n) != pane).for_each(|n| self.fit(n, self.size, asks));
    }

    /// The size of a terminal in the chat pane (TERM-40).
    pub(in crate::core::terms_io) fn resize_pane(&mut self, rows: u16, cols: u16, asks: &mut Vec<TermCmd>) {
        self.pane_size = (rows.max(2), cols.max(10));
        if let Some(n) = self.in_pane() {
            self.fit(n, self.pane_size, asks);
        }
    }

    /// Give slot `n` the size `size`, if it has another one.
    fn fit(&mut self, n: usize, size: (u16, u16), asks: &mut Vec<TermCmd>) {
        if self.sizes[n] == size {
            return;
        }
        self.sizes[n] = size;
        if self.running(n) {
            asks.push(TermCmd::Size { n, size });
        }
    }

    /// The service told what is new: the facts of each slot. A screen stays until its next
    /// snapshot; the screen of a program that ended goes.
    pub(in crate::core::terms_io) fn news(&mut self, news: News) {
        for (n, fact) in news.facts.into_iter().enumerate().take(SLOTS) {
            let screen = self.slots[n].take().and_then(|slot| slot.screen);
            self.slots[n] = fact.map(|fact| Slot { fact, screen });
        }
        self.ended.extend(news.ended);
        self.finished.extend(news.finished);
        self.messages.extend(news.messages);
    }

    /// The snapshots of the screens that changed.
    pub(in crate::core::terms_io) fn screens(&mut self, snaps: Vec<(usize, Snap)>) {
        for (n, snap) in snaps {
            if let Some(slot) = self.slots.get_mut(n).and_then(Option::as_mut) {
                slot.screen = Some(snap);
            }
        }
    }

    /// The full screen and the chat pane do not show a slot without a program.
    fn close_ended(&mut self) {
        if self.view.is_some_and(|n| !self.running(n)) {
            self.view = None;
        }
        if self.pane.is_some_and(|n| !self.running(n)) {
            self.pane = None;
        }
    }

    /// Take the sessions that ended since the last call: their numbers.
    pub(in crate::core::terms_io) fn tick(&mut self) -> Vec<usize> {
        self.close_ended();
        mem::take(&mut self.ended)
    }

    /// The prompts and answers of each Claude Code session since the last call (CLIMSG-1).
    pub(in crate::core::terms_io) fn messages(&mut self) -> Vec<(usize, Message)> {
        mem::take(&mut self.messages)
    }

    /// The sessions whose turn or command ended since the last call (ATTN-1).
    pub(in crate::core::terms_io) fn finished(&mut self) -> Vec<usize> {
        mem::take(&mut self.finished)
    }

    /// Stop each session.
    pub(in crate::core::terms_io) fn stop_all(&mut self, asks: &mut Vec<TermCmd>) {
        self.slots.iter_mut().for_each(|slot| *slot = None);
        self.view = None;
        self.pane = None;
        asks.push(TermCmd::StopAll);
    }
}

#[path = "terminals_shells.rs"]
mod shells;
#[path = "terminals_read.rs"]
mod read;

#[cfg(test)]
#[path = "terminals_tests.rs"]
mod tests;
