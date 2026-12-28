//! A chat thread and its items.
use super::laid::Laid;
use crate::core::shared::{Ask, Item, Items, Outgoing};
use std::mem;
use std::ops::Range;
use std::time::Instant;

/// A file goes with a question when it did not go with one of the last this many questions.
pub const ATTACH_EVERY: usize = 20;

#[derive(Default)]
pub struct Thread {
    pub(in crate::core::agent) items: Items,
    pub(in crate::core::agent) busy: Option<Instant>,
    /// The time of the last event of the agent in this turn (ACT-2).
    pub(in crate::core::agent) news: Option<Instant>,
    pub(in crate::core::agent) session: Option<String>,
    pub(in crate::core::agent) thinking: bool,
    /// Context was sent once in this run.
    pub(in crate::core::agent) primed: bool,
    /// For each question of this run, the file that went with it.
    pub(in crate::core::agent) files: Vec<Option<String>>,
    /// zendo asked the agent to open the session of this thread.
    pub(in crate::core::agent) opened: bool,
    /// Questions that wait for the end of the turn (CLAUDE-66).
    pub(in crate::core::agent) queue: Vec<Outgoing>,
    /// The number of the question of the turn (`Outgoing::n`).
    pub(in crate::core::agent) turn: Option<usize>,
    /// Questions that the chat sent to Claude Code: the hook does not show them again (CLIMSG-4).
    pub(in crate::core::agent) sent_to_cli: Vec<String>,
    /// The chat ended a stopped turn that the agent did not end: the late messages of that turn do
    /// not show (HANDOFF-6).
    pub(in crate::core::agent) dropped: bool,
    /// The first items that are the copy of the thread of the parent of a fork (FORK-1): a new
    /// copy takes their place.
    copied: usize,
    /// The rows of the items at the width of the chat pane (MODEL-7): `update` keeps them.
    pub(super) laid: Laid,
    /// Words for the agent that go before the text of the next question (BG-15).
    notes: Vec<String>,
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

    /// Words for the agent wait for the next question of the thread (BG-15).
    pub(super) fn note(&mut self, text: String) {
        self.notes.push(text);
    }

    /// The text of a question that goes to the agent, after the notes that wait, each once; a
    /// slash command and an empty text go as they are, and the notes wait on (BG-15).
    pub(super) fn with_notes(&mut self, text: String, command: bool) -> String {
        if command || text.is_empty() || self.notes.is_empty() {
            return text;
        }
        let notes = mem::take(&mut self.notes).join("\n");
        format!("{notes}\n\n{text}")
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

/// The reads of the state of the thread for the readers outside the agent (ADR 0048).
impl Thread {
    /// The items of the thread.
    pub fn items(&self) -> &Items {
        &self.items
    }

    /// The start of the turn of the agent, while the agent works.
    pub fn busy(&self) -> Option<Instant> {
        self.busy
    }

    /// The id of the session of the agent of this thread.
    pub fn session(&self) -> Option<&str> {
        self.session.as_deref()
    }

    /// Context was sent once in this run.
    pub fn primed(&self) -> bool {
        self.primed
    }

    /// zendo asked the agent to open the session of this thread.
    pub fn opened(&self) -> bool {
        self.opened
    }

    /// The questions that wait for the end of the turn (CLAUDE-66).
    pub fn queue(&self) -> &[Outgoing] {
        &self.queue
    }

    /// For each question of this run, the file that went with it.
    pub fn files(&self) -> &[Option<String>] {
        &self.files
    }

    /// The chat ended a stopped turn that the agent did not end (HANDOFF-6).
    pub fn dropped(&self) -> bool {
        self.dropped
    }
}

#[cfg(test)]
#[path = "thread_tests.rs"]
mod tests;
