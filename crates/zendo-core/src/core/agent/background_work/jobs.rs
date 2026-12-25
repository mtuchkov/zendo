//! The jobs of the agent in the background as a component (COMP-1, COMP-4, ADR 0008): one job at
//! a time in a throwaway session (a recap, a review, a title and front matter, a name, a title of
//! a float), and the components that decide which job comes: the recaps, the reviews and the
//! metadata. The parent asks the agent and does what an answer brings (COMP-7).
use crate::core::agent::background_work::meta::{self, Metadata};
use crate::core::agent::background_work::recaps::{self, Recaps};
use crate::core::agent::background_work::reviews::{self, Reviews};
use crate::core::shared::TitleJob;
use crate::core::shared::{At, RECAP_PREFIX, RecapInput};
use chrono::{DateTime, Local};
pub use job::RecapJob;
use std::iter;
use std::time::Instant;

mod job;
mod msgs;
mod said;
use said::{meta_said, recap_said, review_said};

/// The job of the agent, and the components that wait for it.
#[derive(Default)]
pub struct Jobs {
    /// The job of the agent in the background: one at a time.
    job: Option<(String, RecapJob)>,
    recaps: Recaps,
    reviews: Reviews,
    meta: Metadata,
    /// The agent runs and told its name, as its link tells (ADR 0008).
    agent_up: bool,
}

/// A message of the jobs.
#[derive(Debug)]
pub enum Msg {
    /// The job starts in the throwaway session `key`: its prompt went to the agent.
    Start {
        key: String,
        job: Box<RecapJob>,
    },
    /// A part of the answer of the job.
    Text(String),
    /// The turn of the job failed with this error.
    Failed(String),
    /// The turn of the job in the throwaway session `key` ended.
    Ended(String),
    /// The agent went down: its job goes.
    Drop,
    /// The agent runs and told its name, or it does not any more.
    AgentUp(bool),
    Recaps(recaps::Msg),
    Reviews(reviews::Msg),
    /// The text `text` of the file `rel` came for its review: the job starts in a throwaway
    /// session, and its prompt goes to the agent (WORK-13).
    Review {
        rel: String,
        text: String,
    },
    Meta(meta::Msg),
    /// The text `text` of the file `rel` came for the question of what it lacks, none when it is
    /// not open; `note`: it is a note. The job starts in a throwaway session, and its prompt goes
    /// to the agent (NOTE-22, NOTE-23).
    MetaStart {
        rel: String,
        text: Option<String>,
        note: bool,
    },
    /// The runtime read the input of a recap, the answer to the command of the recaps (COMP-6).
    Read(recaps::News),
}

/// The agent is free: what the agent group tells the jobs in its order of the jobs (WORK-2, WORK-9,
/// NOTE-22). Each goes to the child of the jobs that it names (COMP-5).
impl Msg {
    /// The next review that waits starts.
    pub fn next_review() -> Msg {
        Msg::Reviews(reviews::Msg::Next)
    }

    /// The next file that waits for its metadata takes its question.
    pub fn next_meta() -> Msg {
        Msg::Meta(meta::Msg::Next)
    }

    /// The next recap that waits, or an automatic one, starts.
    pub fn next_recap() -> Msg {
        Msg::Recaps(recaps::Msg::Next)
    }
}

/// A command of a child of the jobs for the runtime, as plain data (COMP-6).
#[derive(Debug)]
pub enum Cmd {
    /// Read the input of the recap of the first file of `candidates` that needs one (WORK-12):
    /// the command of the recaps.
    ReadRecap {
        candidates: Vec<(String, Option<String>)>,
        auto: bool,
    },
}

/// What the jobs tell their parent.
#[derive(Debug)]
pub enum Out {
    /// The turn of the job in the throwaway session `key` ended, and the jobs gave the job back:
    /// the group tells the agent to forget the session.
    Ended {
        key: String,
    },
    /// The answer of a job that ended, for the part of the root that asked: the answer for the
    /// file `rel` needs its text now, the title of a float, the name of agent session `n` whose
    /// Claude session is `id`; `failed`: the error of the turn. The jobs give the answer of a
    /// review and of a recap to their own children.
    MetaAnswered {
        rel: String,
    },
    TitleAnswered {
        job: TitleJob,
        answer: String,
        failed: Option<String>,
    },
    NameAnswered {
        n: usize,
        id: String,
        answer: String,
    },
    /// What the recaps tell (COMP-3): the recap of the file waits, and the agent has to run;
    /// find the files for an automatic recap; ask the agent for the recap of `input`; keep `text`
    /// as the recap of `rel`, of the text `of_text` with the hash `of_hash`; a line for the status
    /// bar.
    RecapAsked,
    RecapAuto,
    RecapStart {
        input: RecapInput,
        auto: bool,
    },
    RecapKeep {
        rel: String,
        text: String,
        of_hash: String,
        of_text: String,
        auto: bool,
    },
    RecapFlash(String),
    /// A review waits, or a file waits for its metadata: the agent has to run (COMP-3).
    Waits,
    /// The second press of the review key: ask for the review of the open file now.
    ReviewNow,
    /// The first press of the review key: say that a second one asks.
    ReviewHint,
    /// Start the review of the file `rel`.
    ReviewStart(String),
    /// Ask the agent for what the file `rel` lacks.
    MetaAsk(String),
    /// Write `text` into the file `rel`; `what` went in.
    MetaWrite {
        rel: String,
        text: String,
        what: &'static str,
    },
    /// A line of the reviews or the metadata for the status bar, as it is.
    Flash(String),
    /// The job of the throwaway session `key` started: its prompt `text` goes to the agent, which
    /// the group sends.
    Prompt {
        key: String,
        text: String,
    },
    /// A command of the jobs for the runtime, which the parent passes up (COMP-6).
    Do(Cmd),
}

impl Jobs {
    /// The message changes the jobs; `at`: the time of the message (MSG-3).
    pub fn update(&mut self, msg: Msg, at: At) -> Vec<Out> {
        match msg {
            Msg::Start { key, job } => self.job = Some((key, *job)),
            Msg::Text(text) => self.job.iter_mut().for_each(|(_, j)| j.buf.push_str(&text)),
            Msg::Failed(error) => self
                .job
                .iter_mut()
                .for_each(|(_, j)| j.failed = Some(error.clone())),
            Msg::Ended(key) => return self.ended(key, at),
            Msg::Drop => self.job = None,
            Msg::AgentUp(up) => self.agent_up = up,
            Msg::Recaps(msg) => return self.recap_msg(msg, at.instant),
            Msg::Reviews(msg) => return self.review_msg(msg, at),
            Msg::Review { rel, text } => {
                let key = format!("{RECAP_PREFIX}review {rel}");
                let prompt = reviews::prompt(&rel, &text);
                self.job = Some((key.clone(), RecapJob::review(rel, text)));
                return vec![Out::Prompt { key, text: prompt }];
            }
            Msg::Meta(msg) => return self.meta_msg(msg),
            Msg::MetaStart { rel, text, note } => return self.meta_start(rel, text, note, at),
            Msg::Read(news) => {
                // The input that comes ends the read: the agent is free when it runs and has no
                // job.
                let free = self.agent_up && self.job.is_none();
                return self.recap_msg(recaps::Msg::Read { news, free }, at.instant);
            }
        }
        Vec::new()
    }

    /// A message of the metadata: their outs go up as outs of the jobs.
    fn meta_msg(&mut self, msg: meta::Msg) -> Vec<Out> {
        self.meta.update(msg).into_iter().map(meta_said).collect()
    }

    /// The question of what the file `rel` with the text `text` lacks starts on the day of `at`,
    /// when it lacks something; `note`: it is a note (NOTE-22, NOTE-23).
    fn meta_start(&mut self, rel: String, text: Option<String>, note: bool, at: At) -> Vec<Out> {
        let Some((text, meta)) = text.and_then(|t| meta::needs(&t, note).map(|m| (t, m))) else {
            return Vec::new();
        };
        let key = format!("{RECAP_PREFIX}meta {rel}");
        let today = at.local.format("%Y-%m-%d").to_string();
        let prompt = meta::question(meta, &today, &rel, &text);
        self.job = Some((key.clone(), RecapJob::meta(rel, text, meta)));
        vec![Out::Prompt { key, text: prompt }]
    }

    /// The turn in the throwaway session `key` ended: the job of that session goes back, with
    /// its answer to the child that asked; the end of another session, or with no job, is none.
    fn ended(&mut self, key: String, at: At) -> Vec<Out> {
        if self.job.as_ref().is_none_or(|(held, _)| *held != key) {
            return Vec::new();
        }
        let answers = self.job.take().map(|(_, job)| self.answered(job, at));
        iter::once(Out::Ended { key })
            .chain(answers.into_iter().flatten())
            .collect()
    }

    /// The answer of the job that ended goes to the child that asked, a review or a recap; the
    /// answers for the root go up (COMP-3, COMP-7).
    fn answered(&mut self, job: RecapJob, at: At) -> Vec<Out> {
        let answer = match job {
            RecapJob {
                meta: Some(meta),
                rel,
                buf,
                failed,
                ..
            } => {
                return self.meta_msg(meta::Msg::Answered {
                    rel,
                    meta,
                    answer: buf,
                    failed,
                });
            }
            RecapJob {
                title: Some(job),
                buf,
                failed,
                ..
            } => Out::TitleAnswered {
                job,
                answer: buf,
                failed,
            },
            RecapJob {
                name: Some((n, id)),
                buf,
                ..
            } => Out::NameAnswered { n, id, answer: buf },
            job => return self.answered_here(job, at),
        };
        vec![answer]
    }

    /// The answer of a review or of a recap goes to the child that asked.
    fn answered_here(&mut self, job: RecapJob, at: At) -> Vec<Out> {
        let RecapJob {
            rel,
            hash,
            text,
            buf,
            auto,
            failed,
            review,
            ..
        } = job;
        if review {
            return self.review_msg(reviews::Msg::Done { rel, buf, failed }, at);
        }
        let done = recaps::Msg::Done {
            rel,
            answer: buf,
            failed,
            of_hash: hash,
            of_text: text,
            auto,
        };
        self.recap_msg(done, at.instant)
    }

    fn review_msg(&mut self, msg: reviews::Msg, at: At) -> Vec<Out> {
        self.reviews
            .update(msg, at)
            .into_iter()
            .map(review_said)
            .collect()
    }

    /// A message of the recaps, with the file of the recap job (WORK-9). Another job of the file
    /// ends in no recap, so an ask for its recap waits for its turn.
    fn recap_msg(&mut self, msg: recaps::Msg, now: Instant) -> Vec<Out> {
        let recap = self.job.as_ref().filter(|(_, job)| job.is_recap());
        let job = recap.map(|(_, job)| job.rel.as_str());
        self.recaps
            .update(msg, now, job)
            .into_iter()
            .map(recap_said)
            .collect()
    }

    /// The job of the agent in the background.
    pub fn job(&self) -> Option<&RecapJob> {
        self.job.as_ref().map(|(_, job)| job)
    }

    /// The agent writes the recap of the file `rel` now: its job is a recap of it, no other job
    /// of the file (WORK-9).
    pub fn writes_recap_of(&self, rel: &str) -> bool {
        self.job
            .as_ref()
            .is_some_and(|(_, job)| job.is_recap() && job.rel == rel)
    }

    /// The job of the agent asks for the title of the float that opened at `opened` (FLOAT-19).
    pub fn asks_title(&self, opened: DateTime<Local>) -> bool {
        self.job()
            .and_then(|job| job.title.as_ref())
            .is_some_and(|title| title.opened == opened)
    }

    /// The agent has no job in the background, and no input of a recap is read.
    pub fn has_no_job(&self) -> bool {
        self.job.is_none() && !self.recaps.reads()
    }

    /// The agent runs, told its name, has no job in the background, and no input of a recap is
    /// read: the next job can start. The one place that knows that the agent is up (ADR 0008).
    pub fn takes_job(&self) -> bool {
        self.agent_up && self.has_no_job()
    }

    /// The time at which an automatic recap can start, from the settings and the idle user; none
    /// while the automatic recaps are off (WORK-10, WORK-18).
    pub fn recap_at(&self, now: Instant) -> Option<Instant> {
        self.recaps.auto_at(now)
    }

    /// The reviews: the ones that wait, and the one on the screen.
    pub fn reviews(&self) -> &Reviews {
        &self.reviews
    }

    /// Whether the markdown text `text` lacks a title, or front matter but in a note (`note`)
    /// (NOTE-22, NOTE-23).
    pub fn lacks_meta(text: &str, note: bool) -> bool {
        meta::needs(text, note).is_some()
    }

    /// The prompt of the question for the title of the note `rel` with the text `text` on the day
    /// `today` (FLOAT-18).
    pub fn title_prompt(today: &str, rel: &str, text: &str) -> String {
        meta::prompt("TITLE: <the title>\n", today, rel, text)
    }

    /// The title in the answer `answer` of the agent, if it has one (FLOAT-18).
    pub fn title_in(answer: &str) -> Option<String> {
        meta::parse_meta(answer).0
    }
}

#[cfg(test)]
#[path = "jobs_tests.rs"]
mod tests;
