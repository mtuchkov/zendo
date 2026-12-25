//! The messages that the root sends to the waiting view, the titles, the names and the jobs of the
//! group, built here so that the root names no message of a child (COMP-5, step S6). Each one is
//! written by hand: the graph of the app sees a function as an item, not one that a macro writes.
use super::Msg;
use crate::core::agent::meta;
use crate::core::agent::{hold, jobs, names, recaps, reviews, titles};
use crate::core::shared::TitleJob;
use chrono::{DateTime, Local};
use std::path::PathBuf;
use std::time::Instant;

/// The waiting view of the session view (HANDOFF-1 to HANDOFF-10).
impl Msg {
    /// `ctrl-o` while the chat of agent session `n` answers (HANDOFF-1, HANDOFF-2).
    pub fn hold_start(n: usize, at: Instant) -> Msg {
        Msg::Hold(hold::Msg::Start { n, at })
    }

    /// `ctrl-o` in the waiting view: a second one within 5 s stops the turn (HANDOFF-4).
    pub fn hold_again(at: Instant) -> Msg {
        Msg::Hold(hold::Msg::Again(at))
    }

    /// The leave key, or a key of another session (HANDOFF-9, HANDOFF-10).
    pub fn hold_leave() -> Msg {
        Msg::Hold(hold::Msg::Leave)
    }

    /// The turn of agent session `n` ended (HANDOFF-3).
    pub fn hold_turn_ended(n: usize) -> Msg {
        Msg::Hold(hold::Msg::TurnEnded(n))
    }

    /// The time is `at`: a stopped turn that did not end within 5 s (HANDOFF-6).
    pub fn hold_tick(at: Instant) -> Msg {
        Msg::Hold(hold::Msg::Tick(at))
    }
}

/// The titles of the notes of the floats (FLOAT-18 to FLOAT-21, SPEC-7).
impl Msg {
    /// The float that opened at `opened` closed with its note in `path` and the text `text`;
    /// `quiet`: no question goes (FLOAT-19).
    pub fn title_closed(opened: DateTime<Local>, path: PathBuf, text: String, quiet: bool) -> Msg {
        Msg::Titles(titles::Msg::Closed {
            opened,
            path,
            text,
            quiet,
        })
    }

    /// The question for the title of `job`, of the note `rel` with the text `text` on the day
    /// `today`: the link asks the light model while one answers, else the group asks in a throwaway
    /// session of the name model (FLOAT-18, NAMES-15, NAMES-16).
    pub fn title_question(job: TitleJob, today: &str, rel: &str, text: &str) -> Msg {
        let prompt = meta::prompt("TITLE: <the title>\n", today, rel, text);
        Msg::ask_title(job.opened, job.old, prompt)
    }

    /// The answer `answer` for `job`: the title in it, or the error of the turn; `float`: the
    /// text of the float of the job, while it is open (FLOAT-18).
    pub fn title_answer(
        job: TitleJob,
        answer: &str,
        failed: Option<String>,
        float: Option<String>,
    ) -> Msg {
        Msg::Titles(titles::Msg::Answer {
            job,
            title: meta::parse_meta(answer).0,
            failed,
            float,
        })
    }

    /// The file `old` is `new` now: the note of a closed float follows it.
    pub fn title_moved(old: PathBuf, new: PathBuf) -> Msg {
        Msg::Titles(titles::Msg::Moved { old, new })
    }

    /// The note in `path` went to spec: it keeps the name of its file (SPEC-7).
    pub fn title_keeps_name(path: PathBuf) -> Msg {
        Msg::Titles(titles::Msg::KeepName(path))
    }
}

/// The name of an agent session (NAMES-2, NAMES-10, NAMES-17).
impl Msg {
    /// Ask for the name of agent session `n`, whose Claude session is `id`, with the names that
    /// the other sessions took, `taken`: the group asks with the messages of its thread.
    pub fn name_question(n: usize, id: String, taken: Vec<String>) -> Msg {
        Msg::NameQuestion { n, id, taken }
    }

    /// The answer of the name model for the Claude session `id`: `open` while the session still
    /// has no name, with the names that other sessions took.
    pub fn name_answer(id: String, open: bool, taken: Vec<String>, answer: String) -> Msg {
        Msg::Names(names::Msg::Answer {
            id,
            open,
            taken,
            answer,
        })
    }
}

/// The jobs of the agent: the metadata, the reviews and the recaps (WORK).
impl Msg {
    /// After write mode, the file `rel` lacks a title or front matter, or not: it waits for the
    /// agent when it lacks one (NOTE-22).
    pub fn meta_ask(rel: String, lacks: bool) -> Msg {
        Msg::Jobs(jobs::Msg::Meta(meta::Msg::Want { rel, lacks }))
    }

    /// The agent can take the question of the file `rel`, which has the text `text`, none when it
    /// is not open; `note`: it is a note (NOTE-22, NOTE-23).
    pub fn meta_start(rel: String, text: Option<String>, note: bool) -> Msg {
        Msg::Jobs(jobs::Msg::MetaStart { rel, text, note })
    }

    /// The answer for the file `rel` came, and the file has the text `now`, none when it is not
    /// open: the answer goes into it (NOTE-23).
    pub fn meta_done(rel: String, now: Option<String>) -> Msg {
        Msg::Jobs(jobs::Msg::Meta(meta::Msg::Now { rel, now }))
    }

    /// The review key: the second press within the chord asks.
    pub fn review_key() -> Msg {
        Msg::Jobs(jobs::Msg::Reviews(reviews::Msg::Key))
    }

    /// The user asked for a review of `rel`.
    pub fn review_ask(rel: String) -> Msg {
        Msg::Jobs(jobs::Msg::Reviews(reviews::Msg::Ask(rel)))
    }

    /// The open file is `here`: the review of another file goes.
    pub fn review_here(here: Option<String>) -> Msg {
        Msg::Jobs(jobs::Msg::Reviews(reviews::Msg::Here(here)))
    }

    /// The review turn of `rel` ended with the text `buf`, or failed with `failed`.
    pub fn review_done(rel: String, buf: String, failed: Option<String>) -> Msg {
        Msg::Jobs(jobs::Msg::Reviews(reviews::Msg::Done { rel, buf, failed }))
    }

    /// The user asked for a recap of `rel`.
    pub fn recap_ask(rel: String, offline: bool) -> Msg {
        Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Ask { rel, offline }))
    }

    /// A key or a click came: the recaps wait for an idle user (WORK-12).
    pub fn recap_input() -> Msg {
        Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Input))
    }

    /// The settings turn the automatic recaps off (WORK-18).
    pub fn recap_auto_off() -> Msg {
        Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::AutoOff))
    }

    /// Something changed that can give a file a new text.
    pub fn recap_stir() -> Msg {
        Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Stir))
    }

    /// The files for an automatic recap, each with the hash of the text of its recap.
    pub fn recap_auto(candidates: Vec<(String, Option<String>)>) -> Msg {
        Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Auto(candidates)))
    }
}
