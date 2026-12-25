//! The background work in the group (decision D-S6-1, COMP-7, COMP-8): the group gives the failure
//! of the log of a stop to the connection, the one owner of the failures of the log file
//! (COMMAND-8, FAIL-1), a line of the background processes to the thread that it names (BG-7,
//! BG-8), and the prompt of a job to the agent. The scans skip the subtrees of the terminals of the
//! user, a child of the group (BG-2). The root gets the rest: the outs of the jobs and the titles,
//! the groups to place in a thread, the lines for the status bar, the answers of the quit and the
//! commands for the runtime.
use super::{Agent, Cmd, Msg, Out, asks, connection, transcript};
use crate::core::agent::background_work::{self as work, BackgroundWork};
use crate::core::shared::agent;
use crate::core::shared::session::TERMINALS;
use crate::core::shared::{At, Item, SESSIONS};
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
        Msg::Work(work::Msg::quit_processes(ok))
    }

    /// A key right after the question of the quit: `ok` stops the processes, `esc` leaves them
    /// running (BG-4).
    pub fn quit_answer(ok: bool, esc: bool) -> Msg {
        Msg::Work(work::Msg::quit_answer(ok, esc))
    }

    /// `×`: stop the group `pgid` and the processes that it started (BG-3).
    pub fn stop_process(pgid: u32) -> Msg {
        Msg::Work(work::Msg::stop_process(pgid))
    }

    /// A click on a name: the whole command of the group `pgid` in its chat (BG-8).
    pub fn show_process(pgid: u32) -> Msg {
        Msg::Work(work::Msg::show_process(pgid))
    }

    /// `⏵` and `⏷`: the list of the background processes opens and closes (BG-11).
    pub fn toggle_processes() -> Msg {
        Msg::Work(work::Msg::toggle_processes())
    }

    /// The thread of each new group of the last scan, in the order of `Out::Place`; none where a
    /// step of the thread runs its command now (BG-1).
    pub fn processes_placed(threads: Vec<Option<String>>) -> Msg {
        Msg::Work(work::Msg::processes_placed(threads))
    }

    /// The lines of the start for the log of the agent (TRUST-10).
    pub fn log_lines(lines: Vec<String>) -> Msg {
        Msg::Connection(connection::Msg::log_lines(lines))
    }
}

impl Agent {
    /// A message of the background work at the time of the step (MSG-3).
    pub(super) fn work_msg(&mut self, msg: work::Msg, at: At, out: &mut Vec<Out>) {
        let terminals = self.terminal_pids();
        let naming_off = asks::naming_off(&self.connection);
        let outs = self.work.update(msg, at, (&terminals, naming_off));
        self.work_said(outs, at, out);
    }

    /// The message goes to the background work; true when the turn that it gave went
    /// (`work::Out::Took`).
    pub(super) fn work_turn(&mut self, msg: work::Msg, at: At, out: &mut Vec<Out>) -> bool {
        let terminals = self.terminal_pids();
        let naming_off = asks::naming_off(&self.connection);
        let outs = self.work.update(msg, at, (&terminals, naming_off));
        let took = outs.iter().any(|o| matches!(o, work::Out::Took));
        self.work_said(outs, at, out);
        took
    }

    /// What the background work tells: the prompt of a job goes to the agent, and a job that went
    /// makes it forget its session; the failure of the log of a stop goes to the connection, a line
    /// to its thread; a command goes up as a command of the group (COMP-6); the root gets the rest.
    fn work_said(&mut self, outs: Vec<work::Out>, at: At, out: &mut Vec<Out>) {
        use work::Out as W;
        for o in outs {
            match o {
                W::Prompt { key, text } => {
                    let prompt = agent::Cmd::Prompt {
                        key,
                        known: None,
                        text,
                        attach: vec![],
                        reads: vec![],
                    };
                    self.route(Msg::send(prompt), at, out);
                }
                W::Forget(key) => self.route(Msg::send(agent::Cmd::Forget { key }), at, out),
                W::LogFailed(failure) => {
                    let failed = connection::Msg::log_failed(failure);
                    self.route(Msg::Connection(failed), at, out);
                }
                W::Info { key, text } => {
                    let item = transcript::Msg::Item {
                        key,
                        item: Item::Info(text),
                    };
                    self.route(Msg::Transcript(item), at, out);
                }
                W::Stop { pgid, force, label } => {
                    out.push(Out::Ask(Cmd::Stop { pgid, force, label }))
                }
                W::ReadRecap { candidates, auto } => {
                    out.push(Out::Ask(Cmd::ReadRecap { candidates, auto }))
                }
                W::Jobs(o) => out.push(Out::Jobs(o)),
                W::Titles(o) => out.push(Out::Titles(o)),
                W::Place(groups) => out.push(Out::Processes(Said::Place(groups))),
                W::Flash(text) => out.push(Out::Processes(Said::Flash(text))),
                W::MayQuit(may) => out.push(Out::Processes(Said::MayQuit(may))),
                W::QuitNow => out.push(Out::Processes(Said::Answered)),
                W::Took => {}
            }
        }
    }

    /// The processes of the terminals of the user: their subtrees hold no background process.
    fn terminal_pids(&self) -> Vec<u32> {
        let slots = SESSIONS..SESSIONS + TERMINALS;
        slots.filter_map(|n| self.slot_pid(n)).collect()
    }

    /// The process groups of the background processes, which the scans look for (BG-1, BG-13).
    pub fn process_groups(&self) -> Vec<u32> {
        self.work.process_groups()
    }

    /// Background processes run: the screen draws again for their time (BG-1, VIEW-9).
    pub fn processes_run(&self) -> bool {
        !self.work.process_groups().is_empty()
    }

    /// The count of the background processes of the thread `key` (BG-6).
    pub fn process_count(&self, key: &str) -> usize {
        self.work.process_count(key)
    }

    /// A line did not go into the log of the agent in this run (COMMAND-8). Nothing reads it yet:
    /// the user decided on 2026-12-15 that this state gets a journal view later (#355).
    pub fn log_failed(&self) -> bool {
        self.connection.view().log_failed
    }

    /// The rows of the background area of the thread `key`: the line, and the list while it is
    /// open (BG-11).
    pub fn processes_height(&self, key: &str) -> u16 {
        self.work.processes_height(key)
    }

    /// Draw the background line of the thread `key` in the last row of `area`, and the open list
    /// above it, at `now`; the places of the mark, of the names and of the `×` for the mouse
    /// (VIEW-1, BG-8, BG-11, BG-12).
    pub fn draw_processes(
        &self,
        f: &mut Frame,
        area: (Rect, Style),
        key: &str,
        now: Instant,
    ) -> (Option<Rect>, Vec<(Rect, u32, bool)>) {
        self.work.draw(f, area, key, now)
    }

    /// Whether the markdown text `text` lacks a title, or front matter but in a note (`note`): its
    /// file waits for the agent after write mode (NOTE-22, NOTE-23).
    pub fn lacks_meta(text: &str, note: bool) -> bool {
        BackgroundWork::lacks_meta(text, note)
    }
}

#[cfg(test)]
#[path = "processes_tests.rs"]
mod tests;
