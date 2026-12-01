//! The events of the agent in the chat threads, as a component (COMP-1, COMP-4; ADR 0008): the
//! messages, the thoughts, the tool calls and the end of a turn change the transcript of their
//! thread. The parent routes the events of the throwaway sessions elsewhere, answers the agent,
//! keeps the session IDs and starts the next message of the queue (COMP-7).
use crate::agent::ToolState;
use crate::app::{At, Item, Outgoing, Threads, ToolUse};
use std::time::Instant;

/// A message of the transcript: an event of the agent for the thread `key`.
#[derive(Clone, Debug)]
pub enum Msg {
    /// A turn of the thread runs, and an event of it came at this time (ACT-2).
    News { key: String, now: Instant },
    /// The question of the user, as the agent tells it.
    User { key: String, text: String, now: Instant },
    /// A part of the answer of the agent.
    Text { key: String, text: String, now: Instant },
    /// The agent thinks.
    Thought { key: String },
    /// An earlier message of a resumed session.
    Replay { key: String, user: bool, text: String },
    /// The thread has the Claude session `id`; `resumed`: an earlier one.
    Session { key: String, id: String, resumed: bool },
    /// A tool call, new or an update of a known one.
    Tool { key: String, tool: ToolUse, now: Instant },
    /// An item that tells something: a blocked command, an error.
    Item { key: String, item: Item, now: Instant },
    /// The turn ended with `stop`. `held`: the hold of the turn waits for its end.
    TurnEnd { key: String, stop: String, held: bool, now: At },
    /// The agent process ended: no turn runs.
    Exited,
    /// The user asks `out` in the thread: it waits in the queue while a turn runs (CLAUDE-66).
    Ask { key: String, out: Outgoing },
    /// `out` goes to the agent now: the thread shows it and its turn runs.
    Send { key: String, out: Outgoing, now: Instant },
    /// A message of the Claude Code session of the thread (CLIMSG-1, CLIMSG-8, CLIMSG-9).
    Cli { key: String, message: crate::session::Message, now: Instant },
    /// The chat sent `shown` to the Claude Code session of the thread, as `sent` (SESSIONS-4).
    ToCli { key: String, sent: String, shown: String, now: Instant },
}

/// What the transcript tells its parent.
#[derive(Clone, Debug)]
pub enum Out {
    /// Keep the session ID of the thread in the repository (CLAUDE-5).
    KeepSession(String),
    /// A tool call ended: the agent may have changed files.
    Reload,
    /// The turn of a hold ended.
    Held(String),
    /// The turn ended. `follows`: a question of the agent waits; `next`: the next message of the
    /// queue, to send now.
    Ended { key: String, stop: String, follows: bool, next: Option<Outgoing> },
    /// Send `out` to the agent now.
    Dispatch { key: String, out: Outgoing },
    /// Send the prompt `text` with `attach` to the agent in the thread `key`.
    Prompt { key: String, text: String, attach: Vec<crate::agent::Attachment> },
    /// The Claude Code session of the thread answered: its turn ended.
    CliAnswered(String),
}

/// The transcript after the event.
pub fn update(threads: &mut Threads, msg: Msg) -> Vec<Out> {
    match msg {
        Msg::News { key, now } => {
            if let Some(t) = threads.get_mut(&key).filter(|t| t.busy.is_some()) {
                t.news = Some(now);
            }
        }
        Msg::User { key, text, now } => {
            let t = threads.entry(&key);
            if t.busy.is_none() || matches!(t.items.last(), Some(Item::Info(_))) {
                t.push(Item::User(text), now);
            }
        }
        Msg::Text { key, text, now } => {
            let t = threads.entry(&key);
            t.thinking = false;
            match t.items.last_mut() {
                Some(Item::Agent(s)) => s.push_str(&text),
                _ => t.push(Item::Agent(text.trim_start().to_string()), now),
            }
        }
        Msg::Thought { key } => threads.entry(&key).thinking = true,
        Msg::Replay { key, user, text } => replay(threads, &key, user, text),
        Msg::Session { key, id, resumed } => return session(threads, key, id, resumed).into_iter().collect(),
        Msg::Tool { key, tool, now } => return tool_call(threads, &key, tool, now).into_iter().collect(),
        Msg::Item { key, item, now } => threads.entry(&key).push(item, now),
        Msg::TurnEnd { key, stop, held, now } => return turn_end(threads, key, stop, held, now),
        Msg::Ask { key, out } => match threads.get_mut(&key).filter(|t| t.busy.is_some()) {
            Some(t) => t.queue.push(out),
            None => return vec![Out::Dispatch { key, out }],
        },
        Msg::Send { key, out, now } => return send(threads, key, out, now),
        Msg::Cli { key, message, now } => return cli_message(threads, key, message, now).into_iter().collect(),
        Msg::ToCli { key, sent, shown, now } => {
            let t = threads.entry(&key);
            t.sent_to_cli.push(sent);
            t.push(Item::User(shown), now);
            t.push(Item::Info("sent to Claude Code; it queues the message while it works".into()), now);
        }
        Msg::Exited => {
            for t in threads.values_mut() {
                (t.busy, t.dropped, t.primed, t.opened) = (None, false, false, false);
            }
        }
    }
    vec![]
}

/// The question shows in the thread and its turn runs; the session of the thread is kept with
/// its first question (CLAUDE-40).
fn send(threads: &mut Threads, key: String, out: Outgoing, now: Instant) -> Vec<Out> {
    let t = threads.entry(&key);
    t.push(Item::User(out.question), now);
    (t.busy, t.turn, t.news, t.dropped) = (Some(now), Some(out.n), Some(now), false);
    t.primed |= !out.command;
    t.files.push(out.sent);
    let keep = t.session.is_some().then(|| Out::KeepSession(key.clone()));
    keep.into_iter().chain([Out::Prompt { key, text: out.text, attach: out.attach }]).collect()
}

/// A message of Claude Code in the thread: a question that the chat sent shows once; the tool
/// calls between two texts are one item, as the tools of the agent (CLIMSG-4, CLIMSG-9).
fn cli_message(threads: &mut Threads, key: String, message: crate::session::Message, now: Instant) -> Option<Out> {
    use crate::session::{Message, plain};
    let t = threads.entry(&key);
    let tool = |id, title, kind| ToolUse { id, title, kind, state: ToolState::Done, ..Default::default() };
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
        Message::Tool { id, title, kind } => match t.items.last_mut() {
            Some(Item::Tools { uses, .. }) => uses.push(tool(id, title, kind)),
            _ => t.push(Item::Tools { uses: vec![tool(id, title, kind)], started: now, took: None }, now),
        },
        Message::Session { .. } => {}
    }
    None
}

/// A session without a question has no messages to resume: it is kept with its first one
/// (CLAUDE-40).
fn session(threads: &mut Threads, key: String, id: String, resumed: bool) -> Option<Out> {
    let t = threads.entry(&key);
    t.session = Some(id);
    if resumed {
        t.items.insert(0, Item::Info("resumed the earlier thread".into()));
    }
    t.busy.is_some().then_some(Out::KeepSession(key))
}

/// Earlier messages go before the question that is waiting now, if there is one.
fn replay(threads: &mut Threads, key: &str, user: bool, text: String) {
    let t = threads.entry(key);
    let waiting = t.busy.and_then(|_| t.items.iter().rposition(|i| matches!(i, Item::User(_))));
    let at = waiting.unwrap_or(t.items.len());
    let prev = at.checked_sub(1).and_then(|i| t.items.get_mut(i));
    match (prev, user) {
        (Some(Item::Agent(s)), false) => s.push_str(&text),
        (Some(Item::User(s)), true) if at > 0 => s.push_str(&text),
        _ => t.items.insert(at, if user { Item::User(text) } else { Item::Agent(text) }),
    }
}

/// A new tool call joins the run of tools at the end; an update changes the known call, and a
/// call only goes forward.
fn tool_call(threads: &mut Threads, key: &str, mut new: ToolUse, now: Instant) -> Option<Out> {
    let done = new.state == ToolState::Done;
    new.started = Some(now);
    let t = threads.entry(key);
    let known = t.items.iter_mut().rev().find_map(|it| match it {
        Item::Tools { uses, .. } => uses.iter_mut().find(|u| u.id == new.id),
        _ => None,
    });
    match known {
        Some(u) => {
            if !new.title.is_empty() {
                u.title = new.title;
            }
            if !new.kind.is_empty() {
                u.kind = new.kind;
            }
            // An update without a status keeps the state.
            if new.state != ToolState::Pending {
                u.state = new.state;
            }
            u.info.merge(new.info);
        }
        // An update for a call we never saw (e.g. the edit behind a proposal).
        None if new.title.is_empty() => {}
        None => match t.items.last_mut() {
            Some(Item::Tools { uses, .. }) => uses.push(new),
            _ => t.push(Item::Tools { uses: vec![new], started: now, took: None }, now),
        },
    }
    done.then_some(Out::Reload)
}

/// The turn ends: the runs of tools get their time, a stop says so; a held turn ends its hold,
/// else the next message of the queue goes.
fn turn_end(threads: &mut Threads, key: String, stop: String, held: bool, now: At) -> Vec<Out> {
    let t = threads.entry(&key);
    (t.busy, t.thinking) = (None, false);
    for it in t.items.iter_mut().rev() {
        if let Item::Tools { took: took @ None, started: s, .. } = it {
            *took = Some(now.since(*s));
        }
    }
    if stop == "cancelled" {
        t.push(Item::Info("stopped".into()), now.instant);
    }
    if held {
        return vec![Out::Held(key)];
    }
    // `/new` alone sends nothing: the end of the answer rings as with an empty queue (ATTN-5).
    let follows = t.question_waits();
    let next = (!t.queue.is_empty()).then(|| t.queue.remove(0));
    vec![Out::Ended { key, stop, follows, next }]
}

#[cfg(test)]
#[path = "transcript_tests.rs"]
mod tests;
