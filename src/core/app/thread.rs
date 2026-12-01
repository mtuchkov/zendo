//! A chat thread and its items.
use super::*;

/// The key of the first chat thread.
pub const CHAT_KEY: &str = "(chat)";
/// The agent sessions of the chat: F6 to F10.
pub const SESSIONS: usize = 5;

/// The key of the chat thread of session `n`, from 0.
pub fn session_key(n: usize) -> String {
    if n == 0 { CHAT_KEY.into() } else { format!("(chat {})", n + 1) }
}
/// The scope of a question about the note that is not saved yet.
pub const NEW_KEY: &str = "(new note)";
/// A file goes with a question when it did not go with one of the last this many questions.
pub const ATTACH_EVERY: usize = 20;

#[derive(Clone, Debug, Default)]
pub struct ToolUse {
    pub id: String,
    pub title: String,
    pub kind: String,
    /// Where the call is in its life (ACT-1, ACT-8).
    pub state: crate::agent::ToolState,
    /// Its file, error, input, output and exit code; the file from the root of the repository
    /// when it is inside it (ACT-6, ACT-8, INTER-2).
    pub info: crate::agent::ToolInfo,
    /// The user opened the step: its input and output show under its line (INTER-2).
    pub open: bool,
    /// When zendo got the call: a command that starts after it belongs to it (BG-1).
    pub started: Option<Instant>,
}

#[derive(Clone, Debug)]
pub enum Item {
    User(String),
    Agent(String),
    Tools { uses: Vec<ToolUse>, started: Instant, took: Option<Duration> },
    Blocked(String),
    Info(String),
    Error(String),
    /// A question of the agent with choices (ACT-4).
    Question(Box<crate::app::Ask>),
}

#[derive(Default)]
pub struct Thread {
    pub items: Vec<Item>,
    pub busy: Option<Instant>,
    /// The time of the last event of the agent in this turn (ACT-2).
    pub news: Option<Instant>,
    pub session: Option<String>,
    pub thinking: bool,
    /// Context was sent once in this run.
    pub primed: bool,
    /// For each question of this run, the file that went with it.
    pub files: Vec<Option<String>>,
    /// zendo asked the agent to open the session of this thread.
    pub opened: bool,
    /// Questions that wait for the end of the turn (CLAUDE-66).
    pub queue: Vec<Outgoing>,
    /// The number of the question of the turn (`Outgoing::n`).
    pub turn: Option<usize>,
    /// Questions that the chat sent to Claude Code: the hook does not show them again (CLIMSG-4).
    pub sent_to_cli: Vec<String>,
    /// The first item of the Claude session now, after a `/clear` in Claude Code (NAMES-4).
    pub name_from: usize,
    /// The chat ended a stopped turn that the agent did not end: the late messages of that turn do
    /// not show (HANDOFF-6).
    pub dropped: bool,
}

/// A question as it goes to the agent: the text with its context, and the files.
#[derive(Clone, Debug)]
pub struct Outgoing {
    /// What the user asked, as the thread shows it.
    pub question: String,
    pub text: String,
    pub attach: Vec<Attachment>,
    /// The file that went with it, for CLAUDE-26.
    pub sent: Option<String>,
    /// A slash command: no context.
    pub command: bool,
    /// The number of the question among the questions of this zendo process (`Threads::number`):
    /// what the user waits for, until its answer ends (RESP-1).
    pub n: usize,
    /// `/new`: a new thread first; an empty `text` sends nothing (HISTORY-8, HISTORY-9). `question`
    /// keeps `/new`, for the queue and for the way back into the chat input (CLAUDE-34).
    pub fresh: bool,
}

impl Thread {
    /// The numbers of the questions that wait for an answer: the one of the turn, then the queue.
    /// A question keeps its number when it leaves the queue for the agent (RESP-1).
    pub(crate) fn waiting(&self) -> impl Iterator<Item = usize> + '_ {
        self.busy.and(self.turn).into_iter().chain(self.queue.iter().map(|o| o.n))
    }

    /// The file went with one of the last ATTACH_EVERY questions.
    pub fn sent_lately(&self, rel: &str) -> bool {
        self.files.iter().rev().take(ATTACH_EVERY).any(|f| f.as_deref() == Some(rel))
    }

    /// The questions in the queue that go to a new thread: the last `/new` and the ones behind it
    /// (HISTORY-10).
    fn after_new(&self) -> Option<&[Outgoing]> {
        self.queue.iter().rposition(|o| o.fresh).map(|i| &self.queue[i..])
    }

    /// The thread that the next question goes to has the prompt of zendo: this thread, or the new
    /// thread of a `/new` in the queue when a question goes to it before.
    pub fn primed_for_next(&self) -> bool {
        self.after_new().map_or(self.primed, |q| q.iter().any(|o| !o.command && !o.text.is_empty()))
    }

    /// The file went with one of the last questions of the thread that the next question goes to.
    pub fn sent_lately_for_next(&self, rel: &str) -> bool {
        self.after_new().map_or_else(|| self.sent_lately(rel), |q| q.iter().any(|o| o.sent.as_deref() == Some(rel)))
    }

    /// A question of the queue goes to the agent after this turn. `/new` alone sends nothing
    /// (HISTORY-9).
    pub fn question_waits(&self) -> bool {
        self.queue.iter().any(|o| !o.text.is_empty())
    }
}

/// A chip in the chat input: a selection that goes as context, or a file or an image that goes
/// with the prompt.
#[derive(Clone, Debug)]
pub struct Chip {
    pub label: String,
    pub context: Option<String>,
    pub attach: Option<Attachment>,
}

impl App {
    /// Adds an item to the thread of `key`, at the time of the message.
    pub(crate) fn add_item(&mut self, key: &str, item: Item) {
        let now = self.now.instant;
        self.thread(key).push(item, now);
    }
}

impl Thread {
    /// Adds an item to the thread. The time of the run of tools before it stops: the agent moved on.
    pub fn push(&mut self, it: Item, now: Instant) {
        if let Some(Item::Tools { started, took: took @ None, .. }) = self.items.last_mut() {
            *took = Some(now.saturating_duration_since(*started));
        }
        self.items.push(it);
    }
}



#[cfg(test)]
#[path = "thread_tests.rs"]
mod tests;
