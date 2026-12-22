//! The Claude Code session of a thread in the transcript (docs/zendo/sessions.md): its messages
//! and the questions that the chat sends to it (CLIMSG-1, CLIMSG-4, CLIMSG-8, CLIMSG-9,
//! SESSIONS-4).
use super::{Item, Out, Threads, ToolState, ToolUse};
use crate::core::shared::session;
use std::time::Instant;

/// A message of Claude Code in the thread: a question that the chat sent shows once; the tool
/// calls between two texts are one item, as the tools of the agent (CLIMSG-4, CLIMSG-9).
pub(super) fn cli_message(
    threads: &mut Threads,
    key: String,
    message: session::Message,
    now: Instant,
) -> Option<Out> {
    use crate::core::shared::session::{Message, plain};
    let t = threads.entry(&key);
    let tool = |id, title, kind| ToolUse {
        id,
        title,
        kind,
        state: ToolState::Done,
        ..Default::default()
    };
    match message {
        Message::Prompt(p) => match t.sent_to_cli.iter().position(|s| *s == plain(&p)) {
            Some(i) => drop(t.sent_to_cli.remove(i)),
            None => t.push(Item::User(plain(&p)), now),
        },
        Message::Answer(a) => {
            t.push(Item::Agent(a), now);
            return Some(Out::CliAnswered(key));
        }
        Message::Text(a) => t.push(Item::Agent(a), now),
        // Its transcript tells no state of a tool call: it counts as done.
        Message::Tool { id, title, kind } => {
            super::tools::join_tool(t, tool(id, title, kind), now);
        }
        Message::Session { .. } => {}
    }
    None
}

/// The chat sent `shown` to the Claude Code session of the thread `key`, as `sent`; `info`: the
/// line in which the thread says that the command-line tool queues it (SESSIONS-4, BOARD-8).
pub(super) fn to_cli(
    threads: &mut Threads,
    key: &str,
    sent: String,
    shown: String,
    info: Option<String>,
    now: Instant,
) {
    let t = threads.entry(key);
    t.sent_to_cli.push(sent);
    t.push(Item::User(shown), now);
    if let Some(info) = info {
        t.push(Item::Info(info), now);
    }
}
