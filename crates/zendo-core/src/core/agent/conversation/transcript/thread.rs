//! A chat thread and its items.
use super::laid::Laid;
use super::steer::{Held, Steer};
use crate::core::shared::agent::SentTexts;
use crate::core::shared::{Ask, Item, Items, Outgoing};
use std::ops::Range;
use std::time::Instant;

/// A file goes with a question when it did not go with one of the last this many questions.
pub const ATTACH_EVERY: usize = 20;
/// A thread keeps this many of the last texts that went to the agent as user messages (FORK-25).
const SAID: usize = 4;
/// After a restart, a thread offers this many of its last user messages, as the agent replayed
/// them (FORK-25).
const REPLAYED: usize = 3;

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
    /// The messages of `chat.send` and `chat.steer_now` of the turn, and where each is (INTER-1).
    pub(in crate::core::agent) steers: Vec<Steer>,
    /// The messages that `up` took back, and whether each came from the queue (INTER-14).
    pub(in crate::core::agent) taken: Vec<(Outgoing, bool)>,
    /// The last ticket of a request of `chat.steer_now` (TICKET-1).
    pub(in crate::core::agent) urgent: usize,
    /// The messages that the adapter of zendo dropped, for the end of the turn (CLAUDE-75).
    pub(in crate::core::agent) report: Option<Vec<String>>,
    /// When the user stopped the turn: its end is a stop, whatever the agent tells, and with no
    /// end within the stop time zendo ends it (CLAUDE-34, HANDOFF-6).
    pub(in crate::core::agent) stopping: Option<Instant>,
    /// The place of the first item of an answer that came with no turn, while it runs (CLAUDE-77).
    pub(in crate::core::agent) outside: Option<usize>,
    /// The time of the last event of that answer: with no event for its time, it has ended (C-9 of
    /// #132).
    pub(in crate::core::agent) outside_at: Option<Instant>,
    /// The number of the question of the turn (`Outgoing::n`).
    pub(in crate::core::agent) turn: Option<usize>,
    /// The stamp of the item of the question of the turn: the history that a fork shows ends at
    /// it, also when a message that the agent tells goes after it (FORK-13, FORK-24).
    pub(in crate::core::agent) asked: Option<u64>,
    /// Questions that the chat sent to Claude Code: the hook does not show them again (CLIMSG-4).
    pub(in crate::core::agent) sent_to_cli: Vec<String>,
    /// The chat ended a stopped turn that the agent did not end: the late messages of that turn do
    /// not show (HANDOFF-6).
    pub(in crate::core::agent) dropped: bool,
    /// The first items that are the shared history of the thread of the parent of a fork
    /// (FORK-24).
    shared: usize,
    /// The last texts that went to the agent as user messages in this run, the last one last, also
    /// after the end of their turn: a copy of the session ends with one of them (FORK-25).
    said: Vec<String>,
    /// The rows of the items at the width of the chat pane (MODEL-7): `update` keeps them.
    pub(super) laid: Laid,
}

impl Thread {
    /// The number of the first items that are the shared history of the thread of the parent
    /// (FORK-24).
    pub(super) fn shared(&self) -> usize {
        self.shared
    }

    /// The first `n` items are the shared history of the thread of the parent (FORK-24).
    pub(super) fn set_shared(&mut self, n: usize) {
        self.shared = n;
    }

    /// The numbers of the questions that wait for an answer: the one of the turn, then the queue.
    /// A question keeps its number when it leaves the queue for the agent (RESP-1).
    pub(in crate::core) fn waiting(&self) -> impl Iterator<Item = usize> + '_ {
        self.busy
            .and(self.turn)
            .into_iter()
            .chain(self.steers.iter().map(|s| s.out.n))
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
            || self.steers.iter().any(|s| s.at == Held::Zendo)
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

    /// The messages of `chat.send` and `chat.steer_now` that the agent did not get yet, in the
    /// order sent, and whether the agent holds each (INTER-6).
    pub fn steering(&self) -> impl Iterator<Item = (&Outgoing, bool)> {
        self.steers
            .iter()
            .filter(|s| s.at != Held::Read)
            .map(|s| (&s.out, s.at != Held::Zendo))
    }

    /// Each message that waits for the agent, in the order sent: the queue of `chat.send_now` and
    /// the messages of `chat.send` that the agent did not get yet (CLAUDE-66, INTER-8).
    pub fn waiting_messages(&self) -> Vec<&Outgoing> {
        let mut all: Vec<&Outgoing> = self.steering().map(|(o, _)| o).collect();
        all.extend(self.queue.iter());
        all.sort_by_key(|o| o.n);
        all
    }

    /// For each question of this run, the file that went with it.
    pub fn files(&self) -> &[Option<String>] {
        &self.files
    }

    /// The chat ended a stopped turn that the agent did not end (HANDOFF-6).
    pub fn dropped(&self) -> bool {
        self.dropped
    }

    /// The text `text` went to the agent as a user message (FORK-25).
    pub(super) fn said(&mut self, text: String) {
        self.said.push(text);
        if self.said.len() > SAID {
            self.said.remove(0);
        }
    }

    /// The texts that the thread sent last, one of which a copy of its session ends with: the last
    /// texts that went to the agent as user messages in this run, and the messages of its turn.
    /// With none sent in this run, its last user messages, as the agent replayed them (FORK-25).
    pub fn sent_last(&self) -> SentTexts {
        let steers = self.steers.iter().map(|s| s.out.text.clone());
        let texts: Vec<String> = self.said.iter().cloned().chain(steers).collect();
        if !texts.is_empty() {
            return SentTexts {
                texts,
                replayed: false,
            };
        }
        let users = self.items.iter().rev().filter_map(|i| match i {
            Item::User(text) => Some(text.clone()),
            _ => None,
        });
        SentTexts {
            texts: users.take(REPLAYED).collect(),
            replayed: true,
        }
    }
}

#[cfg(test)]
#[path = "thread_tests.rs"]
mod tests;
