//! The test support of the agent pillar (COMP-4, MODEL-3): a test builds the state of the group
//! with the messages that a run sends, and reads it through the facts of the group. No helper
//! here opens a door into a model: each gives the group a message and drops or returns what the
//! group tells.
use super::conversation::transcript::{ChatView, Msg as TranscriptMsg, ViewMsg};
use super::{Agent, Msg, Out, conversation};
use crate::core::shared::{At, Item, Outgoing};

/// The items `items` come into the thread `key`, each as the message of the item that a turn
/// sends, at the time `at`.
pub(in crate::core::agent) fn items(
    g: &mut Agent,
    key: &str,
    items: impl IntoIterator<Item = Item>,
    at: At,
) {
    for item in items {
        drop(g.update(Msg::thread_item(key.to_string(), item), at));
    }
}

/// The thread `key` runs a turn from `at` on: its first question shows while the fork of its
/// tab is made, so no prompt goes to the agent (ASIDE-1, FORK-13).
pub(in crate::core::agent) fn busy(g: &mut Agent, key: &str, question: &str, at: At) {
    let out = Outgoing {
        question: question.into(),
        text: question.into(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 0,
        fresh: false,
        instructions: None,
    };
    drop(g.update(Msg::thread_hold(key.to_string(), out), at));
}

/// The transcript gets the message `msg` at the time `at`, as the group routes it: what the
/// group tells the root.
pub(in crate::core::agent) fn transcript(g: &mut Agent, msg: TranscriptMsg, at: At) -> Vec<Out> {
    g.update(to_thread(msg), at)
}

/// The message of the group that gives the transcript its message `msg`.
pub(in crate::core::agent) fn to_thread(msg: TranscriptMsg) -> Msg {
    Msg::Conversation(conversation::Msg::Transcript(msg))
}

/// The message of the group that gives the view of the chat pane its message `msg`.
pub(in crate::core::agent) fn to_view(msg: ViewMsg) -> Msg {
    Msg::Conversation(conversation::Msg::View(msg))
}

/// The view of the chat pane of the group, for a test that reads what it would draw.
pub(in crate::core::agent) fn chat_view(g: &Agent) -> &ChatView {
    g.conversation.view_in_test()
}
