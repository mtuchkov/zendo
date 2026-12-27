//! The answers of the runtime to the effects of the pillar: one small type for each kind of
//! effect, built by its own constructors (ADR 0043, addendum of step S6). The runtime names no type
//! of a child, and the function of an effect returns the type of that effect, so it cannot route
//! the answer of the log into the path of a stop, nor build a key or a click of the group.
use super::{Msg, background_work, connection};
use crate::core::shared::agent::api::{Api, Asked};
use crate::core::shared::procs::Proc;
use crate::core::shared::{LogFailure, RecapInput};

/// The answers of the light model: the models on the machine, the check of the login, and the
/// answer to one question (NAMES-15, NAMES-21, REKEY-6).
#[derive(Debug, PartialEq, Eq)]
pub struct LightModel(connection::News);

impl LightModel {
    /// The runtime found the light model `names` that names, and `hints` of the key hints.
    pub fn found(names: Option<Api>, hints: Option<Api>) -> LightModel {
        LightModel(connection::News::light_found(names, hints))
    }

    /// The runtime checked the login of the light model: `api` answers, or none (NAMES-21).
    pub fn checked(api: Option<Api>) -> LightModel {
        LightModel(connection::News::light_checked(api))
    }

    /// The answer of the light model to `question`, or its error (NAMES-15, CLAUDE-37, FLOAT-19).
    pub fn answer(question: Asked, result: Result<String, String>) -> LightModel {
        LightModel(connection::News::light_answer(question, result))
    }
}

/// The answer of a scan of the process tree for the background processes (BG-1, BG-7, BG-10).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scan(background_work::Processes);

impl Scan {
    /// A scan: the process of zendo `me`, the processes of its tree, and the groups of the list
    /// that are still there, `exist`.
    pub fn scanned(me: u32, procs: Vec<Proc>, exist: Vec<u32>) -> Scan {
        Scan(background_work::Processes::scanned(me, procs, exist))
    }
}

/// The answers of the stop of a background process group: the refusal of a group that is no
/// background process, and the failure of the line of the stop in the log (BG-3, BG-9, COMMAND-8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop(background_work::Processes);

impl Stop {
    /// The runtime did not signal the group `pgid`, which runs `label`: it is not a background
    /// process (BG-3).
    pub fn refused(pgid: u32, label: String) -> Stop {
        Stop(background_work::Processes::refused(pgid, label))
    }

    /// The line of a stop did not go into the log of the agent (COMMAND-8).
    pub fn log_failed(failure: LogFailure) -> Stop {
        Stop(background_work::Processes::log_failed(failure))
    }
}

/// The answer of the lines of the start for the log of the agent: only a failure answers
/// (TRUST-10, COMMAND-8, FAIL-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLines(LogFailure);

impl LogLines {
    /// A line of the start did not go into the log of the agent.
    pub fn failed(failure: LogFailure) -> LogLines {
        LogLines(failure)
    }
}

/// The answer of the gate of the commands for the agent: the question of the thread `key` did not
/// go to the agent, since the write of a note that it reads failed, for the reason `why`, which
/// names the note (COMMAND-7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotSent {
    key: String,
    why: String,
}

impl NotSent {
    /// The question of the thread `key` did not go, for the reason `why`.
    pub fn because(key: String, why: String) -> NotSent {
        NotSent { key, why }
    }
}

impl NotSent {
    /// The thread and the reason.
    pub(super) fn into_parts(self) -> (String, String) {
        (self.key, self.why)
    }
}

impl From<NotSent> for Msg {
    fn from(answer: NotSent) -> Self {
        Msg::QuestionNotSent(answer)
    }
}

impl LightModel {
    /// The message of the connection that the answer is.
    pub(super) fn into_msg(self) -> Msg {
        Msg::Connection(connection::Msg::News(self.0))
    }
}

impl Scan {
    /// The message of the background work that the answer is.
    pub(super) fn into_msg(self) -> Msg {
        Msg::Work(background_work::Msg::Processes(self.0))
    }
}

impl Stop {
    /// The message of the background work that the answer is.
    pub(super) fn into_msg(self) -> Msg {
        Msg::Work(background_work::Msg::Processes(self.0))
    }
}

/// The answer of the read of the input of a recap: the text of the file and what git has of it,
/// none where no file needs one or its file is not there (WORK-12).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecapRead {
    auto: bool,
    input: Option<RecapInput>,
}

impl RecapRead {
    /// The input `input` of a recap; `auto`: a recap that the user did not ask for.
    pub fn read(auto: bool, input: Option<RecapInput>) -> RecapRead {
        RecapRead { auto, input }
    }

    /// The message of the background work that the answer is.
    pub(super) fn into_msg(self) -> Msg {
        Msg::Work(background_work::Msg::recap_read(self.auto, self.input))
    }
}

impl From<RecapRead> for Msg {
    fn from(answer: RecapRead) -> Self {
        Msg::RecapRead(answer)
    }
}

impl LogLines {
    /// The message of the connection that the answer is.
    pub(super) fn into_msg(self) -> Msg {
        Msg::Connection(connection::Msg::log_failed(self.0))
    }
}

impl From<LightModel> for Msg {
    fn from(answer: LightModel) -> Self {
        Msg::LightModel(answer)
    }
}

impl From<Scan> for Msg {
    fn from(answer: Scan) -> Self {
        Msg::Scan(answer)
    }
}

impl From<Stop> for Msg {
    fn from(answer: Stop) -> Self {
        Msg::Stop(answer)
    }
}

impl From<LogLines> for Msg {
    fn from(answer: LogLines) -> Self {
        Msg::LogLines(answer)
    }
}
