//! The question of the limit of the watches of the file tree (docs/zendo/files/files-watch.md,
//! FILES-104 to FILES-108, FILES-110): when the limit stops the watch, the tree walks at its
//! interval and zendo asks once in the run whether to raise the limit. An answer types the command
//! in the F5 terminal and does not run it: the user runs it and types the password there.

use crate::core::shared::watches::WatchStop;
use std::time::{Duration, Instant};
use std::{iter, str};

/// For this long after the question opens, its keys answer nothing: a key that the user typed for
/// the text under it does not answer, nor type a command in a terminal.
pub const GRACE: Duration = Duration::from_secs(1);

/// What the question of the limit gets; the parent gives the time of the step beside it.
#[derive(Clone, Debug, PartialEq)]
pub enum Msg {
    /// The limit stopped the watch of the folders of the tree: their number, and the limit where
    /// the system tells it (FILES-104). The source of the tree in the runtime tells it.
    Heard(WatchStop),
    /// The user answered, with a key or a click (FILES-105).
    Answer(Answer),
}

/// The answers of the question (FILES-105).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Answer {
    UntilRestart,
    Permanent,
    NotNow,
}

/// What the question asks of its parent.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// Type the command in the F5 terminal, and do not run it.
    Type(String),
    /// Tell this in the status bar, once.
    Tell(String),
}

/// The question that shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    pub folders: usize,
    pub limit: u64,
    /// The limit that the answers set (FILES-110).
    pub new: u64,
    /// When the question opened.
    pub since: Instant,
}

impl Ask {
    /// The words of the question (FILES-105).
    pub fn text(&self) -> String {
        format!(
            "The file tree watches {} folders, and the limit of the watches of the computer is {}. Raise it to {}?",
            grouped(self.folders as u64),
            grouped(self.limit),
            grouped(self.new)
        )
    }
}

/// What the screen shows of the question (VIEW-1): the words of the open question; the screen
/// draws them with the answers and their keys (FILES-105).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    pub question: Option<String>,
}

/// The question of the limit: the one that shows, and whether the run asked it.
#[derive(Debug, Default)]
pub struct WatchLimit {
    asking: Option<Ask>,
    asked: bool,
}

impl WatchLimit {
    pub fn asking(&self) -> Option<&Ask> {
        self.asking.as_ref()
    }

    /// What the screen shows of the question (VIEW-1).
    pub fn view(&self) -> Shown {
        Shown {
            question: self.asking.as_ref().map(Ask::text),
        }
    }

    /// The question takes a message at `at`, the time that the message of the root brought (MSG-3).
    pub fn update(&mut self, msg: Msg, at: Instant) -> Vec<Out> {
        match msg {
            Msg::Heard(_) if self.asked => Vec::new(),
            Msg::Heard(WatchStop {
                folders,
                limit: Some(limit),
            }) => {
                (self.asking, self.asked) = (
                    Some(Ask {
                        folders,
                        limit,
                        new: new_limit(limit, folders),
                        since: at,
                    }),
                    true,
                );
                Vec::new()
            }
            // Without a limit to name there is no question; the walk at the interval is told.
            Msg::Heard(WatchStop { limit: None, .. }) => {
                self.asked = true;
                vec![Out::Tell("the limit of the watches of the system stopped the watch of the file tree: changes show within 5 seconds".to_string())]
            }
            Msg::Answer(_)
                if self
                    .asking
                    .as_ref()
                    .is_some_and(|ask| at < ask.since + GRACE) =>
            {
                Vec::new()
            }
            Msg::Answer(answer) => {
                let Some(ask) = self.asking.take() else {
                    return Vec::new();
                };
                command(answer, ask.new)
                    .map(Out::Type)
                    .into_iter()
                    .collect()
            }
        }
    }
}

/// The least power of two that is at least the limit plus twice the folders (FILES-110).
pub fn new_limit(limit: u64, folders: usize) -> u64 {
    limit
        .saturating_add(2 * folders as u64)
        .checked_next_power_of_two()
        .unwrap_or(u64::MAX)
}

/// The command of an answer: the limit until the restart of the computer (FILES-106), or written
/// to `/etc/sysctl.d` and loaded (FILES-107); none for not now.
fn command(answer: Answer, new: u64) -> Option<String> {
    let set = format!("fs.inotify.max_user_watches={new}");
    let file = "/etc/sysctl.d/90-zendo-inotify.conf";
    match answer {
        Answer::UntilRestart => Some(format!("sudo sysctl -w {set}")),
        Answer::Permanent => Some(format!(
            "echo {set} | sudo tee {file} && sudo sysctl -p {file}"
        )),
        Answer::NotNow => None,
    }
}

/// A number with a comma between each group of three digits.
fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let first = digits.len() % 3;
    let groups = iter::once(&digits[..first])
        .filter(|g| !g.is_empty())
        .chain(
            digits.as_bytes()[first..]
                .chunks(3)
                .map(|c| str::from_utf8(c).unwrap_or_default()),
        );
    groups.collect::<Vec<_>>().join(",")
}

#[cfg(test)]
#[path = "watch_limit_tests.rs"]
mod tests;
