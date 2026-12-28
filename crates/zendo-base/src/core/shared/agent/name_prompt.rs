//! The question for the name of an agent session (docs/zendo/session-names/session-names.md): the
//! first message of the conversation and the last ones, in the prompt for the name model. Plain
//! text of the items of a thread, so that the agent group asks it with no type of the names, a
//! child of the sessions (NAMES-1, NAMES-2, step S6).
use crate::core::shared::{Item, Items};

/// The messages of the conversation in the question for a name, and the length of each.
const MESSAGES: usize = 8;
const MESSAGE_CHARS: usize = 600;

const NAME_PROMPT: &str = "Name this conversation between a user and a coding agent with one short lowercase \
word that tells its topic, such as a module, a feature or a problem. Do not use these names: {{TAKEN}}.\n\
If the conversation does not tell its topic yet, answer `-` alone.\n\
Answer with three such words on one line, the best first, and nothing else.\n\n--- conversation ---\n{{MESSAGES}}";

/// The prompt for the name of the conversation of `items`, with the names that the other sessions
/// took, `taken` (NAMES-2).
pub fn name_prompt(taken: &[String], items: &Items) -> String {
    NAME_PROMPT
        .replace("{{TAKEN}}", &taken.join(", "))
        .replace("{{MESSAGES}}", &conversation(items).0)
}

/// The kind and the text of an item for the question for a name: a message, or the titles of the
/// tool calls.
fn content(i: &Item) -> Option<(&'static str, String)> {
    match i {
        Item::User(s) | Item::Steered(s) => Some(("user", s.clone())),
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
/// the first items to the first message, and of the last items to the last messages. With it, the
/// items that these two walks visited (BUDGET-1): the function counts only the walks that it counts
/// itself, so another walk in it would not show.
pub fn conversation(items: &Items) -> (String, usize) {
    let mut walked = 0;
    let from = items.name_from();
    let Some(first) = items
        .iter_from(from)
        .inspect(|_| walked += 1)
        .position(|i| content(i).is_some())
        .map(|k| from + k)
    else {
        return (String::new(), walked);
    };
    let tail: Vec<_> = items
        .iter()
        .enumerate()
        .rev()
        .inspect(|_| walked += 1)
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
    let text = all
        .iter()
        .map(|(k, s)| format!("{k}: {s}"))
        .collect::<Vec<_>>()
        .join("\n\n");
    (text, walked)
}

#[cfg(test)]
#[path = "name_prompt_tests.rs"]
mod tests;
