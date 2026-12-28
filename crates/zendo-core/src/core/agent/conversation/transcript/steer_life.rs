//! The messages of the transcript about the messages during a turn (INTER-1, INTER-7, CLAUDE-66):
//! a question that comes, the answers of the agent, a tick, the way back with `up`, an answer
//! that comes with no turn, and the end of the agent.
use super::steer::ANSWER_WITHIN;
use super::{Item, Msg, Out, Outgoing, Threads, put_back, steer};
use crate::core::shared::agent::Way;
use std::time::Instant;

/// The message is about the messages during a turn.
pub(super) fn owns(msg: &Msg) -> bool {
    matches!(
        msg,
        Msg::Steering(_)
            | Msg::SteerNow { .. }
            | Msg::Steered { .. }
            | Msg::HandedOver { .. }
            | Msg::Dropped { .. }
            | Msg::SteerTick(_)
            | Msg::TakeBack { .. }
            | Msg::GiveBack { .. }
            | Msg::Stopping(_)
    )
}

/// A message about the messages during a turn changes the threads (`owns`).
pub(super) fn life(threads: &mut Threads, msg: Msg, now: Instant) -> Vec<Out> {
    let kind = threads.steering;
    match msg {
        Msg::Steering(kind) => threads.steering = kind,
        Msg::SteerNow { key } => {
            if let Some(t) = threads.get_mut(&key).filter(|t| t.busy.is_some()) {
                return steer::steer_now(t, &key, None, (kind, now));
            }
        }
        Msg::Steered {
            key,
            ticket,
            outcome,
        } => {
            let t = threads.entry(&key);
            if steer::steered(t, &ticket, outcome, (kind, now)) {
                return after_answer(threads, key);
            }
        }
        Msg::HandedOver { key, ids } => steer::handed_over(threads.entry(&key), &ids, now),
        Msg::Dropped { key, ids } => threads.entry(&key).report = Some(ids),
        Msg::SteerTick(at) => return tick(threads, at),
        Msg::TakeBack { key, text } => {
            let t = threads.entry(&key);
            let gone = steer::take_back(t, &text, now);
            return gone
                .map(|n| Out::Withdrawn { key, ns: vec![n] })
                .into_iter()
                .collect();
        }
        Msg::GiveBack { key, text } => steer::give_back(threads.entry(&key), &text),
        Msg::Stopping(key) => {
            if let Some(t) = threads.get_mut(&key).filter(|t| t.busy.is_some()) {
                t.stopping = Some(now);
            }
        }
        _ => {}
    }
    Vec::new()
}

/// After an answer of the agent to a steering request: when the turn ended and no request waits,
/// the next question goes (INTER-13, A-2 of #132).
fn after_answer(threads: &mut Threads, key: String) -> Vec<Out> {
    let t = threads.entry(&key);
    if t.busy.is_some() {
        return Vec::new();
    }
    steer::next_question(t)
        .map(|out| Out::Dispatch { key, out })
        .into_iter()
        .collect()
}

/// The time is `at`: each steering request with no answer within its time is overdue, and its
/// thread goes on (FAIL-1).
fn tick(threads: &mut Threads, at: Instant) -> Vec<Out> {
    let due: Vec<String> = threads
        .keys()
        .filter(|k| steer::due_at(&threads[k.as_str()]).is_some_and(|d| d <= at))
        .cloned()
        .collect();
    let mut outs = Vec::new();
    for key in due {
        steer::overdue(threads.entry(&key), at);
        outs.extend(after_answer(threads, key));
    }
    // A stop that the agent did not end in its time ends now (C-3 of #132).
    let late: Vec<String> = threads
        .keys()
        .filter(|k| steer::stop_due_at(&threads[k.as_str()]).is_some_and(|d| d <= at))
        .cloned()
        .collect();
    for key in late {
        outs.extend(super::late(threads, &key, at));
    }
    outs
}

/// The question `out` comes to the thread `key`, sent the way `way` at `now`, and gets its
/// number: while a turn runs, it waits or goes to the turn (INTER-1, CLAUDE-66); else it goes now.
pub(in crate::core::agent::conversation::transcript) fn ask(
    threads: &mut Threads,
    key: String,
    out: Outgoing,
    (way, now): (Way, Instant),
) -> Vec<Out> {
    let out = super::super::numbered(threads, out);
    let kind = threads.steering;
    let came = Out::Numbered {
        key: key.clone(),
        n: out.n,
    };
    // A question waits behind a request whose turn ended with no answer yet (C-8 of #132).
    if let Some(t) = threads
        .get_mut(&key)
        .filter(|t| t.busy.is_none() && steer::sending(t))
    {
        t.queue.push(out);
        return vec![came];
    }
    match threads.get_mut(&key).filter(|t| t.busy.is_some()) {
        Some(t) => [came]
            .into_iter()
            .chain(steer::busy_ask(t, &key, out, (way, kind, now)))
            .collect(),
        None => vec![came, Out::Dispatch { key, out }],
    }
}

/// A part `text` of an answer of the agent in the thread `key`. Codex read the messages that it
/// held (CLAUDE-81); an answer that comes with no turn is an answer of its own (CLAUDE-77).
pub(in crate::core::agent::conversation::transcript) fn text(
    threads: &mut Threads,
    key: &str,
    text: &str,
    now: Instant,
) {
    let kind = threads.steering;
    let t = threads.entry(key);
    t.thinking = false;
    let outside = t.busy.is_none() && !t.dropped;
    // An answer with no turn that had no event for its time has ended: a new one starts.
    if t.outside_at
        .is_some_and(|at| now.saturating_duration_since(at) >= ANSWER_WITHIN)
    {
        (t.outside, t.outside_at) = (None, None);
    }
    let last = t.items.len().saturating_sub(1);
    let last_agent = matches!(t.items.last(), Some(Item::Agent(_)));
    if last_agent && !(outside && t.outside.is_none()) {
        t.items
            .append(last, |it| matches!(it, Item::Agent(_)), text);
    } else {
        // A new message is a new step: Codex read what it held (CLAUDE-81, C-10 of #132).
        steer::stepped(t, kind, now);
        t.push(Item::Agent(text.trim_start().to_string()), now);
    }
    if outside && t.outside.is_none() {
        t.outside = Some(t.items.len() - 1);
    }
    if outside {
        t.outside_at = Some(now);
    }
}

/// The agent process ended: no turn runs, and each message that the agent did not read goes back
/// into the input (CLAUDE-4, CLAUDE-34).
pub(in crate::core::agent::conversation::transcript) fn exited(threads: &mut Threads) -> Vec<Out> {
    let keys: Vec<String> = threads.keys().cloned().collect();
    let mut outs = Vec::new();
    for key in keys {
        let t = threads.entry(&key);
        (t.busy, t.dropped, t.primed, t.opened) = (None, false, false, false);
        (t.outside, t.outside_at) = (None, None);
        let report = t.report.take();
        outs.extend(put_back(&key, steer::not_read(t, report)));
    }
    outs
}
