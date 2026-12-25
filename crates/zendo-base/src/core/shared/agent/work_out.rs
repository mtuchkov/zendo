//! What the background work of the agent tells the root (docs/zendo/work.md, BG-1, FLOAT-19):
//! the outs of the jobs, of the titles and of the background processes, as base types, so that
//! the root reads them with no type of a child of the agent pillar (ADR 0043, step S6).
use crate::core::shared::{RecapInput, TitleJob};
use std::path::PathBuf;
use std::time::Instant;

/// A command of a child of the jobs for the runtime, as plain data (COMP-6).
#[derive(Debug)]
pub enum JobsCmd {
    /// Read the input of the recap of the first file of `candidates` that needs one (WORK-12):
    /// the command of the recaps.
    ReadRecap {
        candidates: Vec<(String, Option<String>)>,
        auto: bool,
    },
}

/// What the jobs tell their parent, and the background work tells the root (`Out::Jobs`).
#[derive(Debug)]
pub enum JobsOut {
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
    Do(JobsCmd),
}

/// What the titles tell their parent, and the background work tells the root (`Out::Titles`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TitlesOut {
    /// A question waits: the agent has to run.
    Waits,
    /// Ask for the title of the note of the open float.
    AskFloat(TitleJob),
    /// Ask for the title of the note in `path`.
    Ask { job: TitleJob, path: PathBuf },
    /// The next question went: its float is gone.
    Gone,
    /// The open float gets the text `text` with the title `title` (FLOAT-18).
    IntoFloat { title: String, text: String },
    /// Put `title` into the file of a closed float, in place of `old`; `rename` by the title.
    IntoFile {
        path: PathBuf,
        title: String,
        old: Option<String>,
        rename: bool,
    },
    /// A line for the status bar.
    Flash(String),
}

/// What the background processes and the log of the agent tell the root.
#[derive(Debug)]
pub enum ProcessesOut {
    /// Find the thread of each new background group of a scan, from the process that it runs
    /// under and its start, and give the threads back with the message `processes_placed` of the agent group (COMP-3,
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
