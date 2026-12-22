//! The index of the items of a chat thread (BUDGET-1): for each fact that an event of the agent or
//! a read of the thread asks, the places of the items that have it, so that an event costs in its
//! item and no read walks the items. The place of an item does not change when an item goes before
//! the first one (`Items::insert`); an item that goes between two others moves the places after it.
use super::Item;
#[cfg(test)]
use std::cell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::Instant;

/// What the index knows of one item.
#[derive(Clone, Debug, Default)]
pub(super) struct Facts {
    /// The characters of the item in the conversation for a name (NAMES-1).
    pub size: usize,
    /// The IDs of its tool calls.
    tools: Vec<String>,
    /// The starts of its steps that run commands, and whether each ended (BG-1).
    commands: Vec<(Instant, bool)>,
    /// A run of tools without its time yet.
    open: bool,
    /// A run of tools with a step that has not ended (ACT-1).
    stepping: bool,
    question: bool,
    user: bool,
    /// A message of the agent with text.
    agent: bool,
}

impl Facts {
    /// The facts of `it`; `size`: its size when it is known, else it is counted.
    pub fn of(it: &Item, size: Option<usize>) -> Facts {
        let size = size.unwrap_or_else(|| told_size(it));
        let mut facts = Facts {
            size,
            ..Facts::default()
        };
        match it {
            Item::User(_) => facts.user = true,
            Item::Agent(s) => facts.agent = !s.trim().is_empty(),
            Item::Question(_) => facts.question = true,
            Item::Tools { uses, took, .. } => {
                facts.open = took.is_none();
                facts.stepping = uses.iter().any(|u| !u.state.ended());
                facts.tools = uses.iter().map(|u| u.id.clone()).collect();
                facts.commands = uses
                    .iter()
                    .filter(|u| u.kind == "execute")
                    .filter_map(|u| u.started.map(|s| (s, u.state.ended())))
                    .collect();
            }
            _ => {}
        }
        facts
    }
}

/// The characters of an item in the conversation for a name: a message, or the titles of the tool
/// calls joined by `; ` (NAMES-1, NAMES-10).
pub fn told_size(it: &Item) -> usize {
    match it {
        Item::User(s) | Item::Agent(s) => s.chars().count(),
        Item::Tools { uses, .. } => {
            uses.iter().map(|u| u.title.chars().count()).sum::<usize>()
                + 2 * uses.len().saturating_sub(1)
        }
        _ => 0,
    }
}

/// The places of the items with each fact.
#[derive(Clone, Debug, Default)]
pub(super) struct Index {
    tools: HashMap<String, BTreeSet<i64>>,
    open: BTreeSet<i64>,
    stepping: BTreeSet<i64>,
    questions: BTreeSet<i64>,
    users: BTreeSet<i64>,
    agents: BTreeSet<i64>,
    /// The starts of the steps that run commands, and of those that have not ended, counted.
    commands: BTreeMap<Instant, usize>,
    running: BTreeMap<Instant, usize>,
    /// The place of the first item of the conversation of the Claude session now; none: the first
    /// item of the list, also one that goes before it later (NAMES-4).
    mark: Option<i64>,
    /// The characters of the conversation from the mark.
    size: usize,
}

/// One more or one less of `key` in the counts `of`.
fn count(of: &mut BTreeMap<Instant, usize>, key: Instant, add: bool) {
    let n = of.entry(key).or_default();
    *n = if add { *n + 1 } else { n.saturating_sub(1) };
    if *n == 0 {
        of.remove(&key);
    }
}

fn put(set: &mut BTreeSet<i64>, place: i64, has: bool, add: bool) {
    if has && add {
        set.insert(place);
    } else if has {
        set.remove(&place);
    }
}

impl Index {
    /// The item at `place` has `facts`: `add`, or no longer.
    pub fn set(&mut self, place: i64, facts: &Facts, add: bool) {
        self.places(place, facts, add);
        for (start, ended) in &facts.commands {
            count(&mut self.commands, *start, add);
            if !ended {
                count(&mut self.running, *start, add);
            }
        }
        if self.mark.is_none_or(|m| place >= m) {
            self.size = if add {
                self.size + facts.size
            } else {
                self.size.saturating_sub(facts.size)
            };
        }
    }

    /// The facts of the item at `place` that name its place.
    fn places(&mut self, place: i64, facts: &Facts, add: bool) {
        for id in &facts.tools {
            let places = self.tools.entry(id.clone()).or_default();
            put(places, place, true, add);
            if places.is_empty() {
                self.tools.remove(id);
            }
        }
        put(&mut self.open, place, facts.open, add);
        put(&mut self.stepping, place, facts.stepping, add);
        put(&mut self.questions, place, facts.question, add);
        put(&mut self.users, place, facts.user, add);
        put(&mut self.agents, place, facts.agent, add);
    }

    /// The item at `place` with `facts` moves one place on, as an item goes before it.
    pub fn moved(&mut self, place: i64, facts: &Facts) {
        self.places(place, facts, false);
        self.places(place + 1, facts, true);
    }

    /// An item goes at `place`: a mark after it moves on with its item.
    pub fn inserted(&mut self, place: i64) {
        if let Some(m) = self.mark.as_mut().filter(|m| **m > place) {
            *m += 1;
        }
    }

    /// An item goes before the first item, at `place`: a conversation that starts at the first
    /// item starts at the new one, as with no mark (NAMES-4).
    pub fn fronted(&mut self, place: i64) {
        if self.mark == Some(place + 1) {
            self.mark = Some(place);
        }
    }

    /// The conversation starts at `place`, after the last item.
    pub fn mark(&mut self, place: i64) {
        (self.mark, self.size) = (Some(place), 0);
    }

    pub fn marked(&self) -> Option<i64> {
        self.mark
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn tool(&self, id: &str) -> Option<i64> {
        self.tools.get(id)?.last().copied()
    }

    pub fn open(&self) -> impl Iterator<Item = i64> + '_ {
        self.open.iter().copied()
    }

    /// The last run of tools with a step that has not ended.
    pub fn stepping(&self) -> Option<i64> {
        self.stepping.last().copied()
    }

    pub fn question(&self) -> Option<i64> {
        self.questions.last().copied()
    }

    pub fn user(&self) -> Option<i64> {
        self.users.last().copied()
    }

    /// A question of the user from `from`.
    pub fn asked(&self, from: i64) -> bool {
        self.users.range(from..).next().is_some()
    }

    /// The messages of the agent with text from `from`, at most `n`.
    pub fn agents(&self, from: i64, n: usize) -> impl Iterator<Item = i64> + '_ {
        self.agents.range(from..).copied().take(n)
    }

    /// The start of the newest step that runs commands and started at `at` or before; `running`:
    /// of the steps that have not ended.
    pub fn command_before(&self, at: Instant, running: bool) -> Option<Instant> {
        let of = if running {
            &self.running
        } else {
            &self.commands
        };
        of.range(..=at).next_back().map(|(start, _)| *start)
    }
}

#[cfg(test)]
thread_local! {
    /// The items that walks of the lists visited on this thread.
    static WALKED: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// A walk of the lists visited `n` items.
#[cfg(test)]
pub(super) fn walked(n: usize) {
    WALKED.set(WALKED.get() + n);
}

#[cfg(not(test))]
pub(super) fn walked(_: usize) {}

/// The items that walks of the lists visited on this thread: a test counts the work of an event of
/// the agent (BUDGET-1).
#[cfg(test)]
pub fn items_walked() -> usize {
    WALKED.get()
}

impl super::Items {
    /// The items that the changes after the stamp `seen` changed, the oldest change first, by
    /// their numbers of now; none when a change after `seen` left the log. An item that went
    /// before the first one is no change here: `fronts` tells it.
    pub fn changes_since(&self, seen: u64) -> Option<impl Iterator<Item = usize> + '_> {
        if seen < self.dropped {
            return None;
        }
        let from = self.log.partition_point(|(stamp, _)| *stamp <= seen);
        Some(self.log.range(from..).map(|(_, place)| self.at(*place)))
    }
}
