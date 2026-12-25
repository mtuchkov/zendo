//! The lines of the log of the agent that the start writes, the records of the trust (TRUST-10),
//! as a component (COMP-1, COMP-4): its parent, the connection of the agent group, gives it the
//! lines, the component asks the runtime for the append, and an append that fails shows once in a
//! run, as no success comes to end it (COMMAND-8, FAIL-1). It is the one owner of the failures of
//! the log file: the agent group gives it also the failure of the log of a stop, which the
//! background processes pass up (COMP-7).
use crate::core::shared::LogFailure;

/// The log of the start: whether a failure showed in this run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentLog {
    failed: bool,
}

/// A message of the log of the start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The lines for the log (TRUST-10).
    Append(Vec<String>),
    /// A line did not go into the log (COMMAND-8, FAIL-6).
    Failed(LogFailure),
}

/// A command of the log of the start for the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Add the lines to `.zendo/agent.log`; only a failure answers (COMMAND-8).
    Append(Vec<String>),
}

/// What the log of the start tells its parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// A command for the runtime (COMP-6).
    Do(Cmd),
    /// Words for the status bar, after the words that show, so that a failure hides none (FAIL-1,
    /// COMMAND-8).
    Tell(String),
}

/// What the screen can show of the log of the start (VIEW-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// A line did not go into the log in this run.
    pub failed: bool,
}

impl AgentLog {
    /// Take the message `msg` of the parent.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Append(lines) => vec![Out::Do(Cmd::Append(lines))],
            Msg::Failed(failure) if !self.failed => {
                self.failed = true;
                vec![Out::Tell(failure.words())]
            }
            Msg::Failed(_) => Vec::new(),
        }
    }

    /// What the screen can show of the log of the start (VIEW-1). Nothing reads it yet: the user
    /// decided on 2026-12-15 that this state gets a journal view later (#355).
    pub fn view(&self) -> Shown {
        Shown {
            failed: self.failed,
        }
    }
}

#[cfg(test)]
#[path = "agent_log_tests.rs"]
mod tests;
