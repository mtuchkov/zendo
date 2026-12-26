//! The messages that the agent group gives the background work, built here, so that the agent
//! group names no message of a child of the background work (COMP-5); and the news of the runtime
//! for the background processes (COMP-6).
use super::{Msg, background, jobs, titles};
use crate::core::shared::procs::Proc;
use crate::core::shared::{LogFailure, RecapInput, TitleJob};
use chrono::{DateTime, Local};
use jobs::{Jobs, RecapJob};
use std::path::PathBuf;

/// What the runtime tells the background processes: a scan of the process tree, and the answers of
/// a stop (BG-1, BG-3, COMMAND-8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Processes(background::Msg);

impl Processes {
    /// A scan: the process of zendo `me`, the processes of its tree, and the groups of the list
    /// that are still there, `exist`.
    pub(in crate::core::agent) fn scanned(me: u32, procs: Vec<Proc>, exist: Vec<u32>) -> Processes {
        Processes(background::Msg::Procs { me, procs, exist })
    }

    /// The runtime did not signal the group `pgid`, which runs `label` (BG-3).
    pub(in crate::core::agent) fn refused(pgid: u32, label: String) -> Processes {
        Processes(background::Msg::Refused { pgid, label })
    }

    /// The line of a stop did not go into the log of the agent (COMMAND-8).
    pub(in crate::core::agent) fn log_failed(failure: LogFailure) -> Processes {
        Processes(background::Msg::LogFailed(failure))
    }
}

impl Processes {
    /// The message of the background processes that the news is.
    pub(super) fn into_child(self) -> background::Msg {
        self.0
    }
}

/// The news of the runtime, as the message of the background processes (COMP-6).
impl From<Processes> for Msg {
    fn from(news: Processes) -> Self {
        Msg::Processes(news)
    }
}

/// A message of the background processes, as the message of the group: the tests of the agent
/// group give the steps of a test with no scan so.
impl From<background::Msg> for Msg {
    fn from(msg: background::Msg) -> Self {
        Msg::Processes(Processes(msg))
    }
}

/// The background processes (BG-1 to BG-13).
impl Msg {
    /// The quit; `ok`: the key of `ok` in the keymap, which the question names (BG-4, KEYMAP-11).
    pub(in crate::core::agent) fn quit_processes(ok: Option<String>) -> Msg {
        Msg::Processes(Processes(background::Msg::Quit { ok }))
    }

    /// A key right after the question of the quit (BG-4).
    pub(in crate::core::agent) fn quit_answer(ok: bool, esc: bool) -> Msg {
        Msg::Processes(Processes(background::Msg::Answer { ok, esc }))
    }

    /// `×`: stop the group `pgid` (BG-3).
    pub(in crate::core::agent) fn stop_process(pgid: u32) -> Msg {
        Msg::Processes(Processes(background::Msg::Stop(pgid)))
    }

    /// A click on a name: the whole command of the group `pgid` in its chat (BG-8).
    pub(in crate::core::agent) fn show_process(pgid: u32) -> Msg {
        Msg::Processes(Processes(background::Msg::Show(pgid)))
    }

    /// `⏵` and `⏷`: the list of the background processes opens and closes (BG-11).
    pub(in crate::core::agent) fn toggle_processes() -> Msg {
        Msg::Processes(Processes(background::Msg::ToggleList))
    }

    /// The thread of each new group of the last scan (BG-1).
    pub(in crate::core::agent) fn processes_placed(threads: Vec<Option<String>>) -> Msg {
        Msg::Processes(Processes(background::Msg::Placed(threads)))
    }
}

/// The titles of the notes of the floats (FLOAT-18 to FLOAT-21, SPEC-7).
impl Msg {
    /// The float that opened at `opened` closed with its note in `path` and the text `text`;
    /// `quiet`: no question goes (FLOAT-19).
    pub(in crate::core::agent) fn title_closed(
        opened: DateTime<Local>,
        path: PathBuf,
        text: String,
        quiet: bool,
    ) -> Msg {
        Msg::Titles(titles::Msg::Closed {
            opened,
            path,
            text,
            quiet,
        })
    }

    /// The answer `answer` for `job`: the title in it, or the error of the turn; `float`: the
    /// text of the float of the job, while it is open (FLOAT-18).
    pub(in crate::core::agent) fn title_answer(
        job: TitleJob,
        answer: &str,
        failed: Option<String>,
        float: Option<String>,
    ) -> Msg {
        Msg::Titles(titles::Msg::Answer {
            job,
            title: Jobs::title_in(answer),
            failed,
            float,
        })
    }

    /// The file `old` is `new` now: the note of a closed float follows it.
    pub(in crate::core::agent) fn title_moved(old: PathBuf, new: PathBuf) -> Msg {
        Msg::Titles(titles::Msg::Moved { old, new })
    }

    /// The note in `path` went to spec: it keeps the name of its file (SPEC-7).
    pub(in crate::core::agent) fn title_keeps_name(path: PathBuf) -> Msg {
        Msg::Titles(titles::Msg::KeepName(path))
    }
}

/// The jobs of the agent: the throwaway sessions, the metadata, the reviews and the recaps (WORK).
impl Msg {
    /// The recap of the file `rel`, whose text `text` has the hash `hash`, starts in the throwaway
    /// session `key`; `auto`: a recap that the user did not ask for.
    pub(in crate::core::agent) fn recap_job(
        key: String,
        rel: String,
        hash: String,
        text: String,
        auto: bool,
    ) -> Msg {
        let job = RecapJob {
            rel,
            hash,
            text,
            auto,
            ..RecapJob::default()
        };
        Msg::job_start(key, job)
    }

    /// The job `job` starts in the throwaway session `key`.
    pub(in crate::core::agent) fn job_start(key: String, job: RecapJob) -> Msg {
        Msg::Jobs(jobs::Msg::Start {
            key,
            job: Box::new(job),
        })
    }

    /// The text `text` of the file `rel` came for its review: the job starts (WORK-13).
    pub(in crate::core::agent) fn review_text(rel: String, text: String) -> Msg {
        Msg::Jobs(jobs::Msg::Review { rel, text })
    }

    /// The agent went down: its job goes.
    pub(in crate::core::agent) fn jobs_drop() -> Msg {
        Msg::Jobs(jobs::Msg::Drop)
    }

    /// The agent runs and told its name, or it does not any more (WORK-9).
    pub(in crate::core::agent) fn agent_up(up: bool) -> Msg {
        Msg::Jobs(jobs::Msg::AgentUp(up))
    }

    /// A part of the answer of the job.
    pub(in crate::core::agent) fn job_text(text: String) -> Msg {
        Msg::Jobs(jobs::Msg::Text(text))
    }

    /// The turn of the job failed with the error `text`.
    pub(in crate::core::agent) fn job_failed(text: String) -> Msg {
        Msg::Jobs(jobs::Msg::Failed(text))
    }

    /// The turn of the job in the throwaway session `key` ended.
    pub(in crate::core::agent) fn job_ended(key: String) -> Msg {
        Msg::Jobs(jobs::Msg::Ended(key))
    }

    /// After write mode, the file `rel` lacks a title or front matter, or not (NOTE-22).
    pub(in crate::core::agent) fn meta_ask(rel: String, lacks: bool) -> Msg {
        Msg::Jobs(jobs::Msg::meta_want(rel, lacks))
    }

    /// The agent can take the question of the file `rel`, which has the text `text`, none when it
    /// is not open; `note`: it is a note (NOTE-22, NOTE-23).
    pub(in crate::core::agent) fn meta_start(rel: String, text: Option<String>, note: bool) -> Msg {
        Msg::Jobs(jobs::Msg::MetaStart { rel, text, note })
    }

    /// The answer for the file `rel` came, and the file has the text `now` (NOTE-23).
    pub(in crate::core::agent) fn meta_done(rel: String, now: Option<String>) -> Msg {
        Msg::Jobs(jobs::Msg::meta_now(rel, now))
    }

    /// The review key: the second press within the chord asks.
    pub(in crate::core::agent) fn review_key() -> Msg {
        Msg::Jobs(jobs::Msg::review_key())
    }

    /// The user asked for a review of `rel`.
    pub(in crate::core::agent) fn review_ask(rel: String) -> Msg {
        Msg::Jobs(jobs::Msg::review_ask(rel))
    }

    /// The open file is `here`: the review of another file goes.
    pub(in crate::core::agent) fn review_here(here: Option<String>) -> Msg {
        Msg::Jobs(jobs::Msg::review_here(here))
    }

    /// The review turn of `rel` ended with the text `buf`, or failed with `failed`.
    pub(in crate::core::agent) fn review_done(
        rel: String,
        buf: String,
        failed: Option<String>,
    ) -> Msg {
        Msg::Jobs(jobs::Msg::review_done(rel, buf, failed))
    }

    /// The user asked for a recap of `rel`.
    pub(in crate::core::agent) fn recap_ask(rel: String, offline: bool) -> Msg {
        Msg::Jobs(jobs::Msg::recap_ask(rel, offline))
    }

    /// A key or a click came: the recaps wait for an idle user (WORK-12).
    pub(in crate::core::agent) fn recap_input() -> Msg {
        Msg::Jobs(jobs::Msg::recap_input())
    }

    /// The settings turn the automatic recaps off (WORK-18).
    pub(in crate::core::agent) fn recap_auto_off() -> Msg {
        Msg::Jobs(jobs::Msg::recap_auto_off())
    }

    /// Something changed that can give a file a new text.
    pub(in crate::core::agent) fn recap_stir() -> Msg {
        Msg::Jobs(jobs::Msg::recap_stir())
    }

    /// The files for an automatic recap, each with the hash of the text of its recap.
    pub(in crate::core::agent) fn recap_auto(candidates: Vec<(String, Option<String>)>) -> Msg {
        Msg::Jobs(jobs::Msg::recap_auto(candidates))
    }

    /// The runtime read the input of a recap; none: no file needs one (WORK-12).
    pub(in crate::core::agent) fn recap_read(auto: bool, input: Option<RecapInput>) -> Msg {
        Msg::Jobs(jobs::Msg::recap_read(auto, input))
    }

    /// The next recap that waits, or an automatic one, starts (WORK-2).
    pub(in crate::core::agent) fn next_recap() -> Msg {
        Msg::Jobs(jobs::Msg::next_recap())
    }
}
