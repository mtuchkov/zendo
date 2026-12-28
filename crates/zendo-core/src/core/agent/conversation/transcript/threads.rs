//! The chat threads of the agent sessions: their items, their turns and their queues (ADR 0008).
//! The transcript component (`crate::core::agent::conversation::transcript`) changes them; the view of the chat
//! pane is `ChatView`. The threads do not see the app.
use super::Thread;
use crate::core::shared::agent::Steering;
use crate::core::shared::{Item, Items, ToolUse};
use std::collections::HashMap;
use std::ops;
use std::time::Instant;

#[derive(Default)]
pub struct Threads {
    map: HashMap<String, Thread>,
    /// The last number of a question (`Outgoing::n`).
    asked: usize,
    /// The last number of a list of items: each new thread gets a new one (VIEW-6).
    lists: u64,
    /// The width of the chat pane, as its last fit told it; 0 before the first one (MODEL-7).
    width: usize,
    /// What the agent can do with a message during a turn, as the agent group tells it (INTER-1).
    pub(in crate::core::agent::conversation::transcript) steering: Steering,
}

impl Threads {
    /// A new number for a question; a new thread does not start the numbers again (RESP-1).
    pub(in crate::core::agent::conversation::transcript) fn number(&mut self) -> usize {
        self.asked += 1;
        self.asked
    }

    /// A cycle of a thread: `Fit` at the width of the chat pane, `Settle` of a window (MODEL-7).
    pub(in crate::core::agent::conversation::transcript) fn cycle(
        &mut self,
        msg: super::Msg,
    ) -> Vec<super::Out> {
        match msg {
            super::Msg::Fit { key, width } => {
                self.width = width;
                // The chat shows one thread: the others keep no rows (MODEL-7, BUDGET-1).
                self.map
                    .iter_mut()
                    .filter(|(k, _)| **k != key)
                    .for_each(|(_, t)| t.laid.hide());
                if let Some(t) = self.map.get_mut(&key) {
                    t.fit(width);
                }
            }
            super::Msg::Refit { key, width, hold } if hold || !self.laid_at(&key, width) => {
                return self.cycle(super::Msg::Fit { key, width });
            }
            super::Msg::Refit { .. } => {}
            super::Msg::Settle { key, rows } => {
                if let Some(t) = self.map.get_mut(&key) {
                    t.settle(rows);
                }
            }
            #[cfg(test)]
            super::Msg::Budget { key, bytes } => {
                if let Some(t) = self.map.get_mut(&key) {
                    t.laid.set_budget(bytes);
                }
            }
            #[cfg(test)]
            super::Msg::Spare { key, rows } => {
                if let Some(t) = self.map.get_mut(&key) {
                    t.laid.set_spare(rows);
                }
            }
            _ => {}
        }
        Vec::new()
    }

    /// The laid rows of each thread whose items changed follow them (MODEL-7): a thread with no
    /// change costs a compare.
    pub(in crate::core::agent::conversation::transcript) fn follow(&mut self) {
        let width = self.width;
        self.map.values_mut().for_each(|t| t.follow(width));
    }

    pub fn get(&self, key: &str) -> Option<&Thread> {
        self.map.get(key)
    }

    /// The thread `key` has rows at the width `width`, or has none: a thread that a message made,
    /// or that showed at no width yet, gets its rows with a fit (MODEL-7).
    pub fn laid_at(&self, key: &str, width: usize) -> bool {
        self.get(key).is_none_or(|t| t.laid().width() == width)
    }

    /// The steps of the item `item` of the thread `key`; none when the item is no run of tools
    /// (INTER-2).
    pub fn run_steps(&self, key: &str, item: usize) -> Option<&[ToolUse]> {
        match self.get(key)?.items.get(item)? {
            Item::Tools { uses, .. } => Some(uses),
            _ => None,
        }
    }

    pub(in crate::core::agent::conversation::transcript) fn get_mut(
        &mut self,
        key: &str,
    ) -> Option<&mut Thread> {
        self.map.get_mut(key)
    }

    /// The thread of `key`; a new one when there is none, with a new number of its list of items.
    pub(in crate::core::agent::conversation::transcript) fn entry(
        &mut self,
        key: &str,
    ) -> &mut Thread {
        let lists = &mut self.lists;
        self.map.entry(key.to_string()).or_insert_with(|| {
            *lists += 1;
            let mut t = Thread::default();
            t.items = Items::new(*lists);
            t
        })
    }

    /// `entry` for a unit test that builds a thread with chosen items; not in the program.
    #[cfg(test)]
    pub(in crate::core::agent::conversation::transcript) fn entry_in_test(
        &mut self,
        key: &str,
    ) -> &mut Thread {
        self.entry(key)
    }

    pub(in crate::core::agent::conversation::transcript) fn remove(
        &mut self,
        key: &str,
    ) -> Option<Thread> {
        self.map.remove(key)
    }

    /// The thread of `old` gets the key `new`.
    pub(in crate::core::agent::conversation::transcript) fn rename(
        &mut self,
        old: &str,
        new: String,
    ) {
        if let Some(t) = self.map.remove(old) {
            self.map.insert(new, t);
        }
    }

    pub fn keys(&self) -> impl Iterator<Item = &String> {
        self.map.keys()
    }

    pub fn values(&self) -> impl Iterator<Item = &Thread> {
        self.map.values()
    }

    /// Each thread, to change, for a test.
    #[cfg(test)]
    pub(in crate::core::agent::conversation::transcript) fn values_mut(
        &mut self,
    ) -> impl Iterator<Item = &mut Thread> {
        self.map.values_mut()
    }

    /// The agent answers in the thread of `key`.
    pub fn busy(&self, key: &str) -> bool {
        self.map.get(key).is_some_and(|t| t.busy.is_some())
    }

    /// What the agent can do with a message during a turn (INTER-1, CLAUDE-78).
    pub fn steering(&self) -> Steering {
        self.steering
    }

    /// The agent answers in a thread (WORK-2).
    pub fn any_busy(&self) -> bool {
        self.map.values().any(|t| t.busy.is_some())
    }

    /// The time at which the oldest steering request with no answer is overdue (FAIL-1).
    pub fn steer_due_at(&self) -> Option<Instant> {
        let stops = self.map.values().filter_map(super::steer::stop_due_at);
        self.map
            .values()
            .filter_map(super::steer::due_at)
            .chain(stops)
            .min()
    }
}

impl<Q: AsRef<str> + ?Sized> ops::Index<&Q> for Threads {
    type Output = Thread;

    fn index(&self, key: &Q) -> &Thread {
        &self.map[key.as_ref()]
    }
}

#[cfg(test)]
#[path = "threads_tests.rs"]
mod tests;
