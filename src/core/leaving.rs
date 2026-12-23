//! The leaving group, the parent of the ending of the loop, of the background processes and of
//! the log of the agent (COMP-1, COMP-8, COMP-10): the steps of the quit that the ending asks for
//! stop the background processes (BG-4, WRITE-7), and the background processes pass the failure
//! of the log of a stop up to the log of the agent, the one owner of the failures of the log file
//! (COMMAND-8, FAIL-1). The group decides the messages between its children; the root gets only
//! what goes out of the group: the quit, the end of the actions, the steps of the quit, the new
//! groups to place in a thread, the lines for the chats and the status bar, and the commands for
//! the runtime. The steps of the quit wait for the answer of the terminals, a child of the agent,
//! so the root runs them and gives the group the quit of the background processes (TERM-18).
use crate::core::agent::agent_log::{self, AgentLog};
use crate::core::agent::background::{self, Background};
use crate::core::ending::{self, Ending};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use std::time::Instant;

/// The models of the leaving group.
#[derive(Default)]
pub struct Leaving {
    /// What the steps of the quit decided (WRITE-7).
    ending: Ending,
    /// The background processes, their line, and the question at the quit (BG-1 to BG-13).
    background: Background,
    /// The log of the agent: the lines of the start, and whether a line did not go into it
    /// (TRUST-10, COMMAND-8).
    log: AgentLog,
}

/// A message of the leaving group: the message of one child (COMP-5). The root builds it with the
/// functions below and names no type of a child of the group (COMP-2).
#[derive(Clone, Debug)]
pub enum Msg {
    Ending(ending::Msg),
    Background(background::Msg),
    Log(agent_log::Msg),
}

impl Msg {
    /// The loop leaves with no exit, at an error of its draw (WRITE-7).
    pub fn way_out() -> Self {
        Msg::Ending(ending::Msg::WayOut)
    }

    /// The writes of the exit ended, or their time limit did: the steps of the quit run (WRITE-7).
    pub fn settle() -> Self {
        Msg::Ending(ending::Msg::Settle)
    }

    /// Quit, as the quit key does, also when a quit is asked already: a step of a test with no
    /// key (decision D3 of #188).
    pub fn quit() -> Self {
        Msg::Ending(ending::Msg::Quit)
    }

    /// The run ends with no steps of the quit, as a test ends it (RESP-9, TELEM-9).
    pub fn end_actions() -> Self {
        Msg::Ending(ending::Msg::EndActions)
    }

    /// The steps of the quit decided: zendo ends, or it stays open (SESSIONS-6). Only the core
    /// builds it, so the runtime cannot end the loop with no steps of the quit (CORE-3).
    pub(in crate::core) fn settled(ends: bool) -> Self {
        Msg::Ending(ending::Msg::Settled(ending::Decided(ends)))
    }

    /// The quit reaches the background processes: the first one asks while processes run, a
    /// second one stops them (BG-4). `ok`: the key of `ok` in the keymap, which the question
    /// names (KEYMAP-11).
    pub fn quit_processes(ok: Option<String>) -> Self {
        Msg::Background(background::Msg::Quit { ok })
    }

    /// A key right after the question of the quit: `ok` stops the processes, `esc` leaves them
    /// running (BG-4).
    pub fn answer(ok: bool, esc: bool) -> Self {
        Msg::Background(background::Msg::Answer { ok, esc })
    }

    /// `×`: stop the group `pgid` and the processes that it started (BG-3).
    pub fn stop(pgid: u32) -> Self {
        Msg::Background(background::Msg::Stop(pgid))
    }

    /// A click on a name: the whole command of the group `pgid` in its chat (BG-8).
    pub fn show(pgid: u32) -> Self {
        Msg::Background(background::Msg::Show(pgid))
    }

    /// `⏵` and `⏷`: the list of the background processes opens and closes (BG-11).
    pub fn toggle_list() -> Self {
        Msg::Background(background::Msg::ToggleList)
    }

    /// The thread of each new group of the last scan, in the order of `Out::Place`; none where a
    /// step of the thread runs its command now (BG-1).
    pub fn placed(threads: Vec<Option<String>>) -> Self {
        Msg::Background(background::Msg::Placed(threads))
    }

    /// The lines of the start for the log of the agent (TRUST-10).
    pub fn append(lines: Vec<String>) -> Self {
        Msg::Log(agent_log::Msg::Append(lines))
    }
}

impl From<ending::Msg> for Msg {
    fn from(msg: ending::Msg) -> Self {
        Msg::Ending(msg)
    }
}

impl From<background::Msg> for Msg {
    fn from(msg: background::Msg) -> Self {
        Msg::Background(msg)
    }
}

impl From<agent_log::Msg> for Msg {
    fn from(msg: agent_log::Msg) -> Self {
        Msg::Log(msg)
    }
}

/// A command of the group for the runtime (COMP-6). Both write into `.zendo/agent.log`, so they
/// keep their order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// The stop or the kill signal to a process group, written into the log (BG-3, BG-9).
    Stop(background::Cmd),
    /// Add the lines of the start to the log; only a failure answers (TRUST-10, COMMAND-8).
    Log(agent_log::Cmd),
}

/// What the leaving group tells its parent: what its children tell, but the messages between
/// them, which the group decides.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Quit, as the quit key does; with no `again`, unless a quit is asked already (WRITE-7).
    Quit { again: bool },
    /// The actions that wait get their events (RESP-9).
    EndActions,
    /// Run the steps of the quit, and give the group what they decided (`Msg::settled`).
    Settle,
    /// A command for the runtime (COMP-6).
    Ask(Cmd),
    /// Find the thread of each new group of a scan, from the process that it runs under and its
    /// start, and give the threads back with `Msg::placed` (COMP-3, COMP-9).
    Place(Vec<(u32, Instant)>),
    /// A line in the chat of the thread `key` (BG-7, BG-8).
    Info { key: String, text: String },
    /// A line for the status bar.
    Flash(String),
    /// Words for the status bar, after the words that show, so that a failure of the log hides
    /// none (FAIL-1, COMMAND-8).
    Tell(String),
    /// The quit goes on, or stays asked (BG-4).
    MayQuit(bool),
    /// A key answered the question of the quit: quit now (BG-4).
    Answered,
}

impl Leaving {
    /// The background processes, for the tests.
    pub fn background(&self) -> &Background {
        &self.background
    }

    /// The steps of the quit ended zendo: the loop ends (WRITE-7).
    pub fn ends(&self) -> bool {
        self.ending.view().ends
    }

    /// The process groups of the background processes, which the scans look for (BG-1, BG-13).
    pub fn pgids(&self) -> Vec<u32> {
        self.background.pgids()
    }

    /// Background processes run: the screen draws again for their time (BG-1, VIEW-9).
    pub fn runs(&self) -> bool {
        !self.background.pgids().is_empty()
    }

    /// The count of the background processes of the thread `key` (BG-6).
    pub fn count(&self, key: &str) -> usize {
        self.background.count(key)
    }

    /// The rows of the background area of the thread `key`: the line, and the list while it is
    /// open (BG-11).
    pub fn height(&self, key: &str) -> u16 {
        self.background.height(key)
    }

    /// Draw the background line of the thread `key` and the open list in `area` at `now`; it
    /// gives the places for the mouse (VIEW-1, BG-1, BG-3, BG-8, BG-11).
    pub fn draw(
        &self,
        f: &mut Frame,
        area: Rect,
        style: Style,
        key: &str,
        now: Instant,
    ) -> (Option<Rect>, Vec<(Rect, u32, bool)>) {
        self.background.draw(f, area, style, key, now)
    }

    /// The group takes a message at `at`, the time of the step of the parent (MSG-3); `terminals`
    /// are the processes of the terminals of the user, whose subtrees hold no background process.
    pub fn update(&mut self, msg: Msg, at: Instant, terminals: &[u32]) -> Vec<Out> {
        match msg {
            Msg::Ending(msg) => self.ending_msg(msg),
            Msg::Background(msg) => self.background_msg(msg, at, terminals),
            Msg::Log(msg) => self.log_msg(msg),
        }
    }

    fn ending_msg(&mut self, msg: ending::Msg) -> Vec<Out> {
        let outs = self.ending.update(msg).into_iter();
        outs.map(|out| match out {
            ending::Out::Quit { again } => Out::Quit { again },
            ending::Out::EndActions => Out::EndActions,
            ending::Out::Settle => Out::Settle,
        })
        .collect()
    }

    /// A message of the background processes: the failure of the log of a stop goes to the log of
    /// the agent, which shows one failure in a run, after the line that shows, so a refusal of the
    /// same stop stays in sight (BG-3, FAIL-1, COMMAND-8, COMP-7).
    fn background_msg(&mut self, msg: background::Msg, at: Instant, terms: &[u32]) -> Vec<Out> {
        let outs = self.background.update(msg, at, terms).into_iter();
        outs.flat_map(|out| match out {
            background::Out::LogFailed(failure) => self.log_msg(agent_log::Msg::Failed(failure)),
            background::Out::Do(ask) => vec![Out::Ask(Cmd::Stop(ask))],
            background::Out::Place(groups) => vec![Out::Place(groups)],
            background::Out::Info { key, text } => vec![Out::Info { key, text }],
            background::Out::Flash(text) => vec![Out::Flash(text)],
            background::Out::MayQuit(may) => vec![Out::MayQuit(may)],
            background::Out::Quit => vec![Out::Answered],
        })
        .collect()
    }

    fn log_msg(&mut self, msg: agent_log::Msg) -> Vec<Out> {
        let outs = self.log.update(msg).into_iter();
        outs.map(|out| match out {
            agent_log::Out::Do(ask) => Out::Ask(Cmd::Log(ask)),
            agent_log::Out::Tell(text) => Out::Tell(text),
        })
        .collect()
    }
}

#[cfg(test)]
#[path = "leaving_tests.rs"]
mod tests;
