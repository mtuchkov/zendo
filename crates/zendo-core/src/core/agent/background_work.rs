//! The background work of the agent pillar, a group of the agent group (COMP-1, COMP-8): the job of
//! the agent in a throwaway session with the recaps, the reviews and the metadata that wait for it,
//! the titles of the floats, and the background processes. It tells the agent group what they tell
//! as plain data, but the outs of the jobs and of the titles, which go on to the root (COMP-3,
//! COMP-7); the agent group routes it.
pub(in crate::core::agent) mod background;
pub(in crate::core::agent) mod jobs;
pub(in crate::core::agent) mod meta;
mod msgs;
pub(in crate::core::agent) mod recaps;
pub(in crate::core::agent) mod reviews;
mod said;
pub(in crate::core::agent) mod titles;

pub use msgs::Processes;

use crate::core::shared::agent::{JobsOut, Review};
use crate::core::shared::{At, LogFailure, TitleJob};
use background::Background;
use chrono::{DateTime, Local};
use jobs::{Jobs, RecapJob};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use std::time::Instant;
use titles::Titles;

/// The models of the background work.
#[derive(Default)]
pub struct BackgroundWork {
    /// The job of the agent in the background, and the recaps, reviews and metadata that wait.
    jobs: Jobs,
    /// The closed floats and the questions for their titles (FLOAT-19).
    titles: Titles,
    /// The background processes, their line, and the question at the quit (BG-1 to BG-13).
    background: Background,
}

/// A message of the background work: the message of one child (COMP-5), or a turn that the agent
/// group gives it when it settles.
#[derive(Debug)]
pub enum Msg {
    Jobs(jobs::Msg),
    Titles(titles::Msg),
    /// A message of the background processes, also the news of the runtime.
    Processes(Processes),
    /// Ask for the title of the open float, which opened at the time and has the text, else of a
    /// closed float (FLOAT-18, FLOAT-19).
    TitleTurn(Option<(DateTime<Local>, String)>),
    /// The agent is idle: the next review, else the next file that lacks its metadata, starts
    /// (WORK-2, NOTE-22).
    JobTurn,
}

/// What the background work tells the agent group.
#[derive(Debug)]
pub enum Out {
    /// What the jobs and the titles tell the root.
    Jobs(JobsOut),
    Titles(titles::Out),
    /// Find the thread of each new background group of a scan, from the process that it runs
    /// under and its start (BG-1, COMP-9).
    Place(Vec<(u32, Instant)>),
    /// A line of the background processes for the status bar.
    Flash(String),
    /// The quit goes on, or stays asked (BG-4).
    MayQuit(bool),
    /// A key answered the question of the quit: quit now (BG-4).
    QuitNow,
    /// The job of the throwaway session `key` started: its prompt `text` goes to the agent.
    Prompt {
        key: String,
        text: String,
    },
    /// The job of the throwaway session went: the agent forgets the session.
    Forget(String),
    /// A line in the chat of the thread `key` (BG-7, BG-8).
    Info {
        key: String,
        text: String,
    },
    /// Words for the agent of the thread `key`, which go with its next question (BG-15).
    Note {
        key: String,
        text: String,
    },
    /// The line of a stop did not go into the log of the agent, whose owner shows it once in a run
    /// (COMMAND-8, FAIL-1).
    LogFailed(LogFailure),
    /// Send the stop signal to the process group `pgid`, or the kill signal with `force`, and write
    /// it into the log of the agent with what the group runs, `label` (BG-3, BG-9).
    Stop {
        pgid: u32,
        force: bool,
        label: String,
    },
    /// Read the input of the recap of the first file of `candidates` that needs one (WORK-12).
    ReadRecap {
        candidates: Vec<(String, Option<String>)>,
        auto: bool,
    },
    /// The turn that the agent group gave went: a question or a job started, or the question that
    /// the titles took had no float any more (FLOAT-18, WORK-2).
    Took,
    /// The agent can take a job now, or can no more: it runs, told its name, has no job, and no
    /// input of a recap is read (WORK-9). It comes after the outs of the message that changed it.
    TakesJob(bool),
}

impl BackgroundWork {
    /// The message goes to its child; what the child tells goes up as plain data.
    /// `at`: the time of the message (MSG-3); `terminals`: the processes of the terminals of the
    /// user, whose subtrees hold no background process (BG-2); `naming_off`: nothing names in this
    /// run, so no question for a title is due (PROFILE-14). When the agent starts or stops
    /// taking a job, the work tells it last.
    pub(in crate::core::agent) fn update(
        &mut self,
        msg: Msg,
        at: At,
        facts: (&[u32], bool),
    ) -> Vec<Out> {
        let was = self.takes_job();
        let mut outs = self.apply(msg, at, facts);
        if self.takes_job() != was {
            outs.push(Out::TakesJob(!was));
        }
        outs
    }

    fn apply(&mut self, msg: Msg, at: At, (terminals, naming_off): (&[u32], bool)) -> Vec<Out> {
        match msg {
            Msg::Jobs(msg) => self.jobs_msg(msg, at),
            Msg::Titles(titles::Msg::Typed { .. } | titles::Msg::Next) if naming_off => Vec::new(),
            Msg::Titles(msg) => self.titles_msg(msg),
            Msg::Processes(msg) => {
                let outs = self
                    .background
                    .update(msg.into_child(), at.instant, terminals);
                outs.into_iter().map(said::background_said).collect()
            }
            Msg::TitleTurn(_) if naming_off => Vec::new(),
            Msg::TitleTurn(float) => {
                let typed = float.map(|(opened, text)| titles::Msg::Typed { opened, text });
                let mut outs = typed.map(|m| self.titles_msg(m)).unwrap_or_default();
                if !outs.iter().any(said::title_asked) {
                    outs.extend(self.titles_msg(titles::Msg::Next));
                }
                said::took(outs, said::title_asked)
            }
            Msg::JobTurn => {
                let mut outs = self.jobs.update(jobs::Msg::next_review(), at);
                if !outs.iter().any(said::job_started) {
                    outs.extend(self.jobs.update(jobs::Msg::next_meta(), at));
                }
                let took = outs.iter().any(said::job_started);
                let mut outs: Vec<Out> = outs.into_iter().map(said::jobs_said).collect();
                if took {
                    outs.push(Out::Took);
                }
                outs
            }
        }
    }

    fn jobs_msg(&mut self, msg: jobs::Msg, at: At) -> Vec<Out> {
        let outs = self.jobs.update(msg, at);
        outs.into_iter().map(said::jobs_said).collect()
    }

    fn titles_msg(&mut self, msg: titles::Msg) -> Vec<Out> {
        let outs = self.titles.update(msg);
        outs.into_iter().map(Out::Titles).collect()
    }

    /// The agent can take a job in the background: it runs, told its name, has no job, and no input
    /// of a recap is read (WORK-9, ADR 0008). The group keeps it from `Out::TakesJob`.
    fn takes_job(&self) -> bool {
        self.jobs.takes_job()
    }

    /// The agent has no job in the background, and no input of a recap is read (FILES-29).
    pub(in crate::core::agent) fn has_no_job(&self) -> bool {
        self.jobs.has_no_job()
    }

    /// A throwaway session has the question for the title of the float that opened at `opened`
    /// (FLOAT-19).
    pub(in crate::core::agent) fn asks_title(&self, opened: DateTime<Local>) -> bool {
        self.jobs.asks_title(opened)
    }

    /// The agent writes the recap of the file `rel` now (WORK-9).
    pub(in crate::core::agent) fn writes_recap_of(&self, rel: &str) -> bool {
        self.jobs.view().recap == Some(rel)
    }

    /// The time at which an automatic recap can start; none while the automatic recaps are off
    /// (WORK-2, WORK-10, WORK-18).
    pub(in crate::core::agent) fn recap_at(&self, now: Instant) -> Option<Instant> {
        self.jobs.recap_at(now)
    }

    /// Whether the markdown text `text` lacks a title, or front matter but in a note (`note`)
    /// (NOTE-22, NOTE-23).
    pub(in crate::core::agent) fn lacks_meta(text: &str, note: bool) -> bool {
        Jobs::lacks_meta(text, note)
    }

    /// The prompt of the question for the title of the note `rel` with the text `text` on the day
    /// `today` (FLOAT-18).
    pub(in crate::core::agent) fn title_prompt(today: &str, rel: &str, text: &str) -> String {
        Jobs::title_prompt(today, rel, text)
    }

    /// The process groups of the background processes, which the scans look for (BG-1, BG-13).
    pub(in crate::core::agent) fn process_groups(&self) -> Vec<u32> {
        self.background.pgids()
    }

    /// The count of the background processes of the thread `key` (BG-6).
    pub(in crate::core::agent) fn process_count(&self, key: &str) -> usize {
        self.background.count(key)
    }

    /// The rows of the background area of the thread `key` (BG-11).
    pub(in crate::core::agent) fn processes_height(&self, key: &str) -> u16 {
        self.background.height(key)
    }

    /// Draw the background line of the thread `key` in the last row of `area`, and the open list
    /// above it, at `now`; the places of the mark, of the names and of the `×` for the mouse
    /// (VIEW-1, BG-8, BG-11, BG-12).
    pub(in crate::core::agent) fn draw(
        &self,
        f: &mut Frame,
        (area, style): (Rect, Style),
        key: &str,
        now: Instant,
    ) -> (Option<Rect>, Vec<(Rect, u32, bool)>) {
        self.background.draw(f, area, style, key, now)
    }

    /// The agent reads the file `rel` for its review: the review waits, or its job runs (WORK-13).
    pub(in crate::core::agent) fn reads_for_review(&self, rel: &str) -> bool {
        let jobs = self.jobs.view();
        jobs.review == Some(rel) || jobs.reviews.waits(rel)
    }

    /// The review of the file `rel`, while it shows (WORK-13).
    pub(in crate::core::agent) fn review_of(&self, rel: &str) -> Option<&Review> {
        let shown = self.jobs.view().reviews.shown;
        shown.filter(|r| r.rel == rel)
    }

    /// A closed float waits for its title, or a question for one waits (FLOAT-19).
    pub(in crate::core::agent) fn titles_wait(&self) -> bool {
        self.titles.waits()
    }

    /// The float that opened at `opened`, with the text `text`, waits for a title (FLOAT-18).
    pub(in crate::core::agent) fn title_live(&self, opened: DateTime<Local>, text: &str) -> bool {
        self.titles.live(opened, text)
    }

    /// The note of the float that opened at `opened` keeps the name of its file (SPEC-7).
    pub(in crate::core::agent) fn title_keeps_name(&self, opened: DateTime<Local>) -> bool {
        self.titles.keeps_name(opened)
    }
}

/// The jobs of a throwaway session that a question for a name or a title starts where no light
/// model answers (NAMES-16, FLOAT-19).
impl Msg {
    /// The job of the name of agent session `n`, whose Claude session is `id`, starts in the
    /// throwaway session `key`.
    pub(in crate::core::agent) fn name_job(key: String, n: usize, id: String) -> Msg {
        let job = RecapJob {
            name: Some((n, id)),
            ..RecapJob::default()
        };
        Msg::job_start(key, job)
    }

    /// The job of the title `job` starts in the throwaway session `key`.
    pub(in crate::core::agent) fn title_job(key: String, job: TitleJob) -> Msg {
        let job = RecapJob {
            title: Some(job),
            ..RecapJob::default()
        };
        Msg::job_start(key, job)
    }
}

#[cfg(test)]
#[path = "background_work_tests.rs"]
mod tests;
