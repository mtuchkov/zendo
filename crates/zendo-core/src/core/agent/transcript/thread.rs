//! A chat thread and its items.
use super::laid::Laid;
use crate::core::shared::{Ask, Item, Items, Outgoing};
use std::ops::Range;
use std::time::Instant;

/// The key of the first chat thread.
pub const CHAT_KEY: &str = "(chat)";
pub use crate::core::shared::SESSIONS;

/// The key of the chat thread of session `n`, from 0.
pub fn session_key(n: usize) -> String {
    if n == 0 {
        CHAT_KEY.into()
    } else {
        format!("(chat {})", n + 1)
    }
}
/// The scope of a question about the note that is not saved yet.
pub const NEW_KEY: &str = "(new note)";
/// A file goes with a question when it did not go with one of the last this many questions.
pub const ATTACH_EVERY: usize = 20;

#[derive(Default)]
pub struct Thread {
    pub items: Items,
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
    /// The chat ended a stopped turn that the agent did not end: the late messages of that turn do
    /// not show (HANDOFF-6).
    pub dropped: bool,
    /// The first items that are the copy of the thread of the parent of a fork (FORK-1): a new
    /// copy takes their place.
    copied: usize,
    /// The rows of the items at the width of the chat pane (MODEL-7): `update` keeps them.
    pub(super) laid: Laid,
}

impl Thread {
    /// The number of the first items that are the copy of the thread of the parent (FORK-1).
    pub(super) fn copied(&self) -> usize {
        self.copied
    }

    /// The first `n` items are the copy of the thread of the parent (FORK-1).
    pub(super) fn set_copied(&mut self, n: usize) {
        self.copied = n;
    }

    /// The numbers of the questions that wait for an answer: the one of the turn, then the queue.
    /// A question keeps its number when it leaves the queue for the agent (RESP-1).
    pub(in crate::core) fn waiting(&self) -> impl Iterator<Item = usize> + '_ {
        self.busy
            .and(self.turn)
            .into_iter()
            .chain(self.queue.iter().map(|o| o.n))
    }

    /// The file went with one of the last ATTACH_EVERY questions.
    fn sent_lately(&self, rel: &str) -> bool {
        self.files
            .iter()
            .rev()
            .take(ATTACH_EVERY)
            .any(|f| f.as_deref() == Some(rel))
    }

    /// The questions in the queue that go to a new thread: the last `/new` and the ones behind it
    /// (HISTORY-10).
    fn after_new(&self) -> Option<&[Outgoing]> {
        self.queue
            .iter()
            .rposition(|o| o.fresh)
            .map(|i| &self.queue[i..])
    }

    /// The thread that the next question goes to has the prompt of zendo: this thread, or the new
    /// thread of a `/new` in the queue when a question goes to it before.
    pub fn primed_for_next(&self) -> bool {
        self.after_new().map_or(self.primed, |q| {
            q.iter().any(|o| !o.command && !o.text.is_empty())
        })
    }

    /// The file went with one of the last questions of the thread that the next question goes to.
    pub fn sent_lately_for_next(&self, rel: &str) -> bool {
        self.after_new().map_or_else(
            || self.sent_lately(rel),
            |q| q.iter().any(|o| o.sent.as_deref() == Some(rel)),
        )
    }

    /// A question of the queue goes to the agent after this turn. `/new` alone sends nothing
    /// (HISTORY-9).
    pub fn question_waits(&self) -> bool {
        self.queue.iter().any(|o| !o.text.is_empty())
    }
}

impl Thread {
    /// The question of the agent that waits for the user in this thread.
    pub fn asking(&self) -> Option<&Ask> {
        let at = self.items.last_question()?;
        if let Item::Question(a) = &self.items[at] {
            Some(a.as_ref()).filter(|a| !a.done)
        } else {
            None
        }
    }

    /// The laid rows of the items (MODEL-7).
    pub fn laid(&self) -> &Laid {
        &self.laid
    }

    /// The laid rows follow the items, at the width `width`.
    pub(super) fn follow(&mut self, width: usize) {
        self.laid.follow(width, &self.items);
    }

    /// A cycle of the laid rows: they follow the items, and a part of the guessed items is counted.
    pub(super) fn fit(&mut self, width: usize) {
        self.laid.fit(width, &self.items);
    }

    /// The items with a row in `rows` are laid, and the sums follow.
    pub(super) fn settle(&mut self, rows: Range<usize>) {
        self.laid.settle(rows, &self.items);
    }

    /// Adds an item to the thread. The time of the run of tools before it stops: the agent moved on.
    pub fn push(&mut self, it: Item, now: Instant) {
        let running = |it: &Item| matches!(it, Item::Tools { took: None, .. });
        self.items.change_last(running, |it| {
            if let Item::Tools { started, took, .. } = it {
                *took = Some(now.saturating_duration_since(*started))
            }
        });
        self.items.push(it);
    }
}

#[cfg(test)]
#[path = "thread_tests.rs"]
mod tests;
