//! The line of the status bar as a component (COMP-1, COMP-4): a message that shows for a while,
//! and the messages that wait for it to end, so that no message hides another (ENV-7). It also
//! says the failures that the runtime tells the root (FAIL-1). The time comes from the message of
//! the root, which the parent gives to `update` beside each message: the component reads no clock
//! (MSG-3).
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How long a message shows.
pub const FLASH: Duration = Duration::from_secs(4);

/// The message of the status bar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// The message that shows, and since when.
    flash: Option<(String, Instant)>,
    /// The messages that wait for the one that shows to end (ENV-7).
    later: VecDeque<String>,
    /// The kinds of failure of the commands whose success tells nothing that showed in this run:
    /// each shows once, as no success comes to end it (COMMAND-8, FAIL-1).
    shown: Vec<Once>,
}

/// A kind of failure that shows once in a run (COMMAND-8, FAIL-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Once {
    Log,
    Copy,
}

/// What the status bar shows of the component (VIEW-1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// The message that shows, if one does.
    pub said: Option<String>,
}

/// A message of the status bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Show this now, in place of the message that shows.
    Say(String),
    /// Show these one after another, each for the time of a message (ENV-7).
    SayEach(Vec<String>),
    /// Show the message that shows with these words after it, in place of it.
    Append(String),
    /// The time of the root passed: a message whose time is over goes, and the next that waits
    /// shows.
    Tick,
    /// The message that shows goes when it is this one, no longer true, and the next that waits
    /// shows.
    Unsay(String),
    /// A command of the kind `command` ended by a defect of zendo, with `error`; the answer of
    /// the command, when it has one, comes beside this message (COMMAND-2, FAIL-1).
    CommandFailed { command: String, error: String },
    /// The watch of the folders of the documents did not start, for this reason: the look of
    /// each second goes on (FAIL-1).
    WatchFailed(String),
    /// The watch of the folders of the tree did not start, for this reason: the tree walks at its
    /// interval (FAIL-1).
    TreeWatchFailed(String),
    /// A line of the log of the agent did not go into the log `file`, with `error`: a failure of
    /// a command whose success tells nothing (COMMAND-8, FAIL-6).
    LogFailed { file: PathBuf, error: String },
    /// No tool of the clipboard of the system took a copy: the copy went only to the clipboard of
    /// the terminal; `tools` are the tools that zendo tried (COMMAND-8, FAIL-6).
    CopyFailed { tools: Vec<String> },
}

impl Status {
    /// Take the message `msg` of the parent at the time `at` of the message of the root (MSG-3).
    pub fn update(&mut self, msg: Msg, at: Instant) {
        match msg {
            Msg::Say(text) => self.flash = Some((text, at)),
            Msg::SayEach(texts) => {
                self.later.extend(texts);
                if self.flash.is_none() {
                    self.next(at);
                }
            }
            Msg::Append(more) => {
                let said = self.flash.take().map(|(text, _)| text).unwrap_or_default();
                self.flash = Some((format!("{said} · {more}"), at));
            }
            Msg::Tick if self.over(at) => self.next(at),
            Msg::Unsay(text) if self.shows(&text) => self.next(at),
            Msg::Tick | Msg::Unsay(_) => {}
            Msg::CommandFailed { command, error } => {
                self.flash = Some((format!("zendo: {command} failed: {error}"), at));
            }
            Msg::WatchFailed(why) => {
                let text =
                    format!("the watch of {why} did not start: changes show within a second");
                self.flash = Some((text, at));
            }
            Msg::TreeWatchFailed(why) => {
                let text = format!(
                    "the watch of the folders of the tree did not start ({why}): changes show within 5 seconds"
                );
                self.flash = Some((text, at));
            }
            Msg::LogFailed { file, error } => {
                let text = format!("zendo cannot write its log {}: {error}", file.display());
                self.once(Once::Log, text, at);
            }
            Msg::CopyFailed { tools } => {
                let text = format!(
                    "the copy went only to the terminal: no clipboard tool took it ({})",
                    tools.join(", ")
                );
                self.once(Once::Copy, text, at);
            }
        }
    }

    /// `text` shows from `at` when no failure of the kind `kind` showed in this run (FAIL-1).
    fn once(&mut self, kind: Once, text: String, at: Instant) {
        if !self.shown.contains(&kind) {
            self.shown.push(kind);
            self.flash = Some((text, at));
        }
    }

    /// What the status bar shows (VIEW-1).
    pub fn view(&self) -> Shown {
        Shown {
            said: self.flash.as_ref().map(|(text, _)| text.clone()),
        }
    }

    /// The time at which the message that shows is over.
    pub fn ends_at(&self) -> Option<Instant> {
        self.flash.as_ref().map(|(_, at)| *at + FLASH)
    }

    /// The time of the message that shows is over at `at`.
    fn over(&self, at: Instant) -> bool {
        let from = self.flash.as_ref().map(|(_, from)| *from);
        from.is_some_and(|from| at.saturating_duration_since(from) > FLASH)
    }

    /// The message that shows is `text`.
    fn shows(&self, text: &str) -> bool {
        self.flash.as_ref().is_some_and(|(shown, _)| shown == text)
    }

    /// The next message that waits shows from `at`, if one waits.
    fn next(&mut self, at: Instant) {
        self.flash = self.later.pop_front().map(|text| (text, at));
    }
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
