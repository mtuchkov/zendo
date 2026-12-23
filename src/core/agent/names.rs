//! The names of the agent sessions as a component (COMP-1, COMP-4;
//! docs/zendo/session-names/session-names.md): from the first agent message of a Claude session,
//! also while the turn runs, the agent names the conversation in a throwaway session, so the
//! question for the name is not in the thread (NAMES-1, NAMES-9). A name belongs to a session ID
//! and does not change while that session lasts (NAMES-3, NAMES-17). The component decides when a
//! question is due and which word names the session; the parent asks the agent or its API, and
//! keeps the names in the state of the repository (COMP-7).
use crate::core::shared::items::Told;
use crate::core::shared::{Item, Items};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// More characters of the conversation before the next question for a name (NAMES-10).
const STEP_CHARS: usize = 200;
/// More time of a running turn before the next question for a name (NAMES-10).
pub const STEP_TIME: Duration = Duration::from_secs(30);
/// The longest name: one word of at most this many letters.
const LONGEST: usize = 12;
/// The messages of the conversation in the question for a name, and the length of each.
const MESSAGES: usize = 8;
const MESSAGE_CHARS: usize = 600;

pub const NAME_PROMPT: &str = "Name this conversation between a user and a coding agent with one short lowercase \
word that tells its topic, such as a module, a feature or a problem. Do not use these names: {{TAKEN}}.\n\
If the conversation does not tell its topic yet, answer `-` alone.\n\
Answer with three such words on one line, the best first, and nothing else.\n\n--- conversation ---\n{{MESSAGES}}";

/// The last question for the name of a Claude session without a name (NAMES-10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The size of the conversation then: see `told`.
    pub size: usize,
    pub at: Instant,
}

/// For each Claude session ID: the last question for its name.
#[derive(Clone, Debug, Default)]
pub struct Names {
    asked: HashMap<String, Asked>,
}

/// A message of the names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Agent session `n` has Claude session `id` without a name, and a conversation that `told`
    /// tells; its turn runs since `busy`. A question for its name goes when the conversation has a
    /// question and a complete agent message (see `told`), and the question is due.
    Check {
        n: usize,
        id: String,
        told: Told,
        busy: Option<Instant>,
        now: Instant,
    },
    /// The answer for the name of Claude session `id` came. `open`: the agent session still has
    /// this Claude session, and it has no name yet; `taken`: the names of the other sessions.
    Answer {
        id: String,
        open: bool,
        taken: Vec<String>,
        answer: String,
    },
}

/// What the names tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// Ask for the name of agent session `n`, Claude session `id`, now.
    Ask { n: usize, id: String },
    /// `name` names Claude session `id`.
    Named { id: String, name: String },
}

impl Names {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Check {
                n,
                id,
                told: conversation_told,
                busy,
                now,
            } => {
                let Some(size) = told(conversation_told) else {
                    return vec![];
                };
                if !due(size, busy, self.asked.get(&id), now) {
                    return vec![];
                }
                self.asked.insert(id.clone(), Asked { size, at: now });
                vec![Out::Ask { n, id }]
            }
            Msg::Answer {
                id,
                open,
                taken,
                answer,
            } => {
                let name = pick(&answer, &taken).filter(|_| open);
                name.map(|name| Out::Named { id, name })
                    .into_iter()
                    .collect()
            }
        }
    }

    /// The last question for the name of Claude session `id`.
    pub fn asked(&self, id: &str) -> Option<&Asked> {
        self.asked.get(id)
    }

    /// The time at which a turn that runs since `busy` is long enough for the next question for
    /// the name of session `id` (NAMES-10); none before the first question.
    pub fn next_at(&self, id: &str, busy: Instant) -> Option<Instant> {
        Some(busy.max(self.asked.get(id)?.at) + STEP_TIME)
    }
}

/// The size of the conversation in characters, when it has a question of the user and a complete
/// agent message: one that a later item follows, or any one after the turn (NAMES-1).
pub fn told(told: Told) -> Option<usize> {
    (told.asked && told.complete).then_some(told.size)
}

/// True when the next question for a name is due: the first one at once, the next ones after more
/// characters or more time of a running turn with something new (NAMES-10).
fn due(size: usize, busy: Option<Instant>, last: Option<&Asked>, now: Instant) -> bool {
    let Some(last) = last else { return true };
    let ran =
        busy.is_some_and(|start| now.saturating_duration_since(start.max(last.at)) >= STEP_TIME);
    size >= last.size + STEP_CHARS || (ran && size > last.size)
}

/// The kind and the text of an item for the question for a name: a message, or the titles of the
/// tool calls.
fn content(i: &Item) -> Option<(&'static str, String)> {
    match i {
        Item::User(s) => Some(("user", s.clone())),
        Item::Agent(s) => Some(("agent", s.clone())),
        Item::Tools { uses, .. } => Some((
            "tools",
            uses.iter()
                .map(|u| u.title.as_str())
                .collect::<Vec<_>>()
                .join("; "),
        )),
        _ => None,
    }
}

/// The first message of the conversation and the last ones, for the question for a name: a walk of
/// the first items to the first message, and of the last items to the last messages.
pub fn conversation(items: &Items) -> String {
    let from = items.name_from();
    let Some(first) = items
        .iter_from(from)
        .position(|i| content(i).is_some())
        .map(|k| from + k)
    else {
        return String::new();
    };
    let tail: Vec<_> = items
        .iter()
        .enumerate()
        .rev()
        .take_while(|(k, _)| *k > first)
        .filter_map(|(_, i)| content(i))
        .take(MESSAGES - 1)
        .collect();
    let mut all: Vec<(&str, String)> = content(&items[first])
        .into_iter()
        .chain(tail.into_iter().rev())
        .collect();
    all.iter_mut()
        .for_each(|(_, s)| *s = s.chars().take(MESSAGE_CHARS).collect());
    all.iter()
        .map(|(k, s)| format!("{k}: {s}"))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The first word of the last line of the answer that can be a name and is free (NAMES-2).
fn pick(answer: &str, taken: &[String]) -> Option<String> {
    let line = answer.lines().rev().find(|l| !l.trim().is_empty())?;
    line.split(|c: char| !c.is_alphanumeric() && c != '-')
        .map(|w| w.trim_matches('-').to_lowercase())
        .filter(|w| (2..=LONGEST).contains(&w.chars().count()))
        .find(|w| !taken.contains(w))
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
