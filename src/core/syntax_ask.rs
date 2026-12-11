//! The question at start about the extensions of the repository that no syntax covers
//! (SYNTAX-2): a component with its own messages. The list waits until the user stops typing and
//! no other popup shows, so that a key meant for the chat or the note does not answer it
//! (SYNTAX-13).

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The pause of the input after which the question shows.
pub const QUIET: Duration = Duration::from_secs(1);

/// The messages of the question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyntaxMsg {
    /// The start asked for the search (SYNTAX-1).
    Asked,
    /// The search found these extensions; it counts only while the start waits for it (TICKET-1).
    /// `file` is the settings file that a change of `[highlight]` goes to (REPO-3).
    Found { exts: Vec<String>, file: PathBuf },
    /// The user typed, pasted or clicked at this time.
    Heard(Instant),
    /// A step ended at `now`; `free`: no other popup shows.
    Settle { now: Instant, free: bool },
    /// The answer: yes, no, or none for `esc` (SYNTAX-15).
    Answer(Option<bool>),
}

/// What the parent does after an answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyntaxOut {
    /// Open a chat of the agent about these extensions (SYNTAX-3).
    AskAgent(Vec<String>),
    /// Add these extensions to `[highlight] declined` (SYNTAX-4).
    Decline(Vec<String>),
}

#[derive(Debug, Default)]
pub struct SyntaxAsk {
    /// The start waits for the answer of the search.
    searching: bool,
    /// The list that waits for a pause.
    waiting: Option<Vec<String>>,
    /// The list that the popup shows.
    asking: Option<Vec<String>>,
    /// The time of the last key, paste or click.
    input_at: Option<Instant>,
    /// The settings file that a change of `[highlight]` goes to, from the search (REPO-3).
    file: PathBuf,
}

impl SyntaxAsk {
    pub fn update(&mut self, msg: SyntaxMsg) -> Option<SyntaxOut> {
        match msg {
            SyntaxMsg::Asked => self.searching = true,
            // An empty list asks nothing (SYNTAX-2).
            SyntaxMsg::Found { exts, file } if std::mem::take(&mut self.searching) && !exts.is_empty() => (self.waiting, self.file) = (Some(exts), file),
            SyntaxMsg::Found { .. } => {}
            SyntaxMsg::Heard(at) => self.input_at = Some(at),
            SyntaxMsg::Settle { now, free } => self.settle(now, free),
            SyntaxMsg::Answer(yes) => return self.asking.take().and_then(|exts| yes.map(|yes| if yes { SyntaxOut::AskAgent(exts) } else { SyntaxOut::Decline(exts) })),
        }
        None
    }

    /// The list that waits shows now, if the input paused and no other popup shows.
    fn settle(&mut self, now: Instant, free: bool) {
        if free && self.input_at.is_none_or(|at| now >= at + QUIET) && self.waiting.is_some() {
            self.asking = self.waiting.take();
        }
    }

    /// The time when the list that waits may show, while it waits for a pause that is not over and
    /// no other popup shows (`free`). Behind another popup the list needs no wake: the step that
    /// closes that popup shows it.
    pub fn due(&self, now: Instant, free: bool) -> Option<Instant> {
        self.waiting.as_ref().and(self.input_at).map(|at| at + QUIET).filter(|at| free && *at > now)
    }

    /// The settings file that a change of `[highlight]` goes to; none before the search.
    pub fn file(&self) -> Option<&Path> {
        Some(self.file.as_path()).filter(|f| !f.as_os_str().is_empty())
    }

    /// The extensions that the popup asks about, while it shows.
    pub fn asking(&self) -> Option<&[String]> {
        self.asking.as_deref()
    }
}

#[cfg(test)]
#[path = "syntax_ask_tests.rs"]
mod tests;
