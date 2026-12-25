//! The background processes and the log of the agent in the group (decision D-S6-1, COMP-7,
//! COMP-8): the group gives the failure of the log of a stop to the log of the agent, the one owner
//! of the failures of the log file (COMMAND-8, FAIL-1), and a line of the background processes to
//! the thread that it names (BG-7, BG-8). The scans skip the subtrees of the terminals of the
//! user, a child of the group (BG-2). The root gets the rest: the groups to place in a thread, the
//! lines for the status bar, the answers of the quit and the commands for the runtime.
use super::{Agent, Cmd, Msg, Out};
use crate::core::agent::agent_log::{self, Out as LogOut};
use crate::core::agent::background::{self, Bg, Out as BgOut};
use crate::core::agent::transcript;
use crate::core::shared::procs::Proc;
use crate::core::shared::session::TERMINALS;
use crate::core::shared::{At, Item, LogFailure, SESSIONS};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use std::time::Instant;

/// What the background processes and the log of the agent tell the root.
#[derive(Debug)]
pub enum Said {
    /// Find the thread of each new background group of a scan, from the process that it runs
    /// under and its start, and give the threads back with `Msg::processes_placed` (COMP-3,
    /// COMP-9).
    Place(Vec<(u32, Instant)>),
    /// A line of the background processes for the status bar.
    Flash(String),
    /// Words for the status bar, after the words that show, so that a failure of the log of the
    /// agent hides none (FAIL-1, COMMAND-8).
    Tell(String),
    /// The quit goes on, or stays asked (BG-4).
    MayQuit(bool),
    /// A key answered the question of the quit: quit now (BG-4).
    Answered,
}

impl Msg {
    /// The quit reaches the background processes: the first one asks while processes run, a
    /// second one stops them (BG-4). `ok`: the key of `ok` in the keymap, which the question
    /// names (KEYMAP-11).
    pub fn quit_processes(ok: Option<String>) -> Msg {
        Msg::Background(background::Msg::Quit { ok })
    }

    /// A key right after the question of the quit: `ok` stops the processes, `esc` leaves them
    /// running (BG-4).
    pub fn quit_answer(ok: bool, esc: bool) -> Msg {
        Msg::Background(background::Msg::Answer { ok, esc })
    }

    /// `×`: stop the group `pgid` and the processes that it started (BG-3).
    pub fn stop_process(pgid: u32) -> Msg {
        Msg::Background(background::Msg::Stop(pgid))
    }

    /// A click on a name: the whole command of the group `pgid` in its chat (BG-8).
    pub fn show_process(pgid: u32) -> Msg {
        Msg::Background(background::Msg::Show(pgid))
    }

    /// `⏵` and `⏷`: the list of the background processes opens and closes (BG-11).
    pub fn toggle_processes() -> Msg {
        Msg::Background(background::Msg::ToggleList)
    }

    /// The thread of each new group of the last scan, in the order of `Out::Place`; none where a
    /// step of the thread runs its command now (BG-1).
    pub fn processes_placed(threads: Vec<Option<String>>) -> Msg {
        Msg::Background(background::Msg::Placed(threads))
    }

    /// The lines of the start for the log of the agent (TRUST-10).
    pub fn log_lines(lines: Vec<String>) -> Msg {
        Msg::Log(agent_log::Msg::Append(lines))
    }

    /// A scan of the runtime: the process of zendo `me`, the processes of its tree, and the groups
    /// of the list that are still there, `exist` (BG-1, BG-7, BG-9, BG-10).
    pub fn processes_scanned(me: u32, procs: Vec<Proc>, exist: Vec<u32>) -> Msg {
        Msg::Background(background::Msg::Procs { me, procs, exist })
    }

    /// The runtime did not signal the group `pgid`, which runs `label`: it is not a background
    /// process (BG-3).
    pub fn stop_refused(pgid: u32, label: String) -> Msg {
        Msg::Background(background::Msg::Refused { pgid, label })
    }

    /// The line of a stop did not go into the log of the agent (COMMAND-8).
    pub fn stop_log_failed(failure: LogFailure) -> Msg {
        Msg::Background(background::Msg::LogFailed(failure))
    }

    /// A line of the start did not go into the log of the agent (COMMAND-8, FAIL-6).
    pub fn start_log_failed(failure: LogFailure) -> Msg {
        Msg::Log(agent_log::Msg::Failed(failure))
    }

    /// The background process `pgid`, which runs `label` since `started`, in the thread `key`: a
    /// step of a test with no scan (BG-1).
    pub fn process_found(pgid: u32, label: String, started: Instant, key: String) -> Msg {
        let found = Bg {
            pgid,
            label,
            started,
            key,
            stopping: None,
        };
        Msg::Background(background::Msg::Found(vec![found]))
    }
}

impl Cmd {
    /// The signal that the command sends to a process group and writes into the log of the
    /// agent: the group, the kill signal in place of the stop signal, and what the group runs
    /// (BG-3, BG-9).
    pub fn signal(&self) -> Option<(u32, bool, &str)> {
        match self {
            Cmd::Background(background::Cmd::Stop { pgid, force, label }) => {
                Some((*pgid, *force, label.as_str()))
            }
            _ => None,
        }
    }

    /// The lines of the start that the command adds to the log of the agent (TRUST-10).
    pub fn log_lines(&self) -> Option<&[String]> {
        match self {
            Cmd::Log(agent_log::Cmd::Append(lines)) => Some(lines),
            _ => None,
        }
    }
}

/// The news of the scans and the answer of a stop, as the runtime gives them (COMP-6, ADR 0043).
impl From<background::Msg> for Msg {
    fn from(msg: background::Msg) -> Self {
        Msg::Background(msg)
    }
}

/// The failure of the lines of the start, as the runtime gives it (COMMAND-8, ADR 0043).
impl From<agent_log::Msg> for Msg {
    fn from(msg: agent_log::Msg) -> Self {
        Msg::Log(msg)
    }
}

impl Agent {
    /// A message of the background processes at the time of the step (MSG-3).
    pub(super) fn background_msg(&mut self, msg: background::Msg, at: At, out: &mut Vec<Out>) {
        let terminals = self.terminal_pids();
        for said in self.background.update(msg, at.instant, &terminals) {
            match said {
                BgOut::LogFailed(failure) => self.log_msg(agent_log::Msg::Failed(failure), out),
                BgOut::Info { key, text } => {
                    let item = transcript::Msg::Item {
                        key,
                        item: Item::Info(text),
                    };
                    self.route(Msg::Transcript(item), at, out);
                }
                BgOut::Do(ask) => out.push(Out::Ask(Cmd::Background(ask))),
                BgOut::Place(groups) => out.push(Out::Processes(Said::Place(groups))),
                BgOut::Flash(text) => out.push(Out::Processes(Said::Flash(text))),
                BgOut::MayQuit(may) => out.push(Out::Processes(Said::MayQuit(may))),
                BgOut::Quit => out.push(Out::Processes(Said::Answered)),
            }
        }
    }

    /// A message of the log of the agent: it shows one failure in a run, after the line that
    /// shows, so a refusal of the same stop stays in sight (BG-3, FAIL-1, COMMAND-8).
    pub(super) fn log_msg(&mut self, msg: agent_log::Msg, out: &mut Vec<Out>) {
        out.extend(self.log.update(msg).into_iter().map(|said| match said {
            LogOut::Do(ask) => Out::Ask(Cmd::Log(ask)),
            LogOut::Tell(text) => Out::Processes(Said::Tell(text)),
        }));
    }

    /// The processes of the terminals of the user: their subtrees hold no background process.
    fn terminal_pids(&self) -> Vec<u32> {
        let slots = SESSIONS..SESSIONS + TERMINALS;
        slots.filter_map(|n| self.slot_pid(n)).collect()
    }

    /// The background processes, in the order in which zendo found them (BG-1).
    pub fn processes(&self) -> &[Bg] {
        self.background.list()
    }

    /// The process groups of the background processes, which the scans look for (BG-1, BG-13).
    pub fn process_groups(&self) -> Vec<u32> {
        self.background.pgids()
    }

    /// Background processes run: the screen draws again for their time (BG-1, VIEW-9).
    pub fn processes_run(&self) -> bool {
        !self.background.pgids().is_empty()
    }

    /// The count of the background processes of the thread `key` (BG-6).
    pub fn process_count(&self, key: &str) -> usize {
        self.background.count(key)
    }

    /// A line did not go into the log of the agent in this run (COMMAND-8). Nothing reads it yet:
    /// the user decided on 2026-12-15 that this state gets a journal view later (#355).
    pub fn log_failed(&self) -> bool {
        self.log.view().failed
    }

    /// The list of the background processes is open under `⏷` (BG-11).
    pub fn processes_open(&self) -> bool {
        self.background.open()
    }

    /// The rows of the background area of the thread `key`: the line, and the list while it is
    /// open (BG-11).
    pub fn processes_height(&self, key: &str) -> u16 {
        self.background.height(key)
    }

    /// Draw the background line of the thread `key` in the last row of `area`, and the open list
    /// above it, at `now`; the places of the mark, of the names and of the `×` for the mouse
    /// (VIEW-1, BG-8, BG-11, BG-12).
    pub fn draw_processes(
        &self,
        f: &mut Frame,
        (area, style): (Rect, Style),
        key: &str,
        now: Instant,
    ) -> (Option<Rect>, Vec<(Rect, u32, bool)>) {
        self.background.draw(f, area, style, key, now)
    }
}

#[cfg(test)]
#[path = "processes_tests.rs"]
mod tests;
