//! The messages during a turn at the end of a turn, at a stop, at a late answer, and at the way
//! back with `up` (docs/zendo/chat-during-an-answer.md): what leaves the thread, what goes next,
//! and what goes back into the input.
use super::{ANSWER_WITHIN, Held, Item, Outgoing, Steer, SteerOutcome, Thread, wire_id};
use std::mem;
use std::time::Instant;

/// Where a message is whose request got the answer `outcome` after the end of its turn: the end
/// handed over each message that the agent held or took (`Read`, which leaves the thread), unless
/// the drop report names it; a message that no turn took waits in zendo (C-4 of #132).
pub(super) fn after_end(outcome: SteerOutcome, agent: bool, dropped: bool) -> Held {
    match outcome {
        _ if dropped => Held::Zendo,
        SteerOutcome::Held | SteerOutcome::Injected => Held::Read,
        SteerOutcome::Failed if agent => Held::Read,
        SteerOutcome::Failed | SteerOutcome::PromptRequired => Held::Zendo,
    }
}

/// After the end of the turn, the messages that the agent got leave the thread, and the drop
/// report goes once no request waits for its answer.
pub(super) fn settle_after_end(t: &mut Thread) {
    if t.busy.is_some() {
        return;
    }
    t.steers.retain(|s| s.at != Held::Read);
    if !sending(t) {
        t.report = None;
    }
}

/// The turn of `t` ended in the waiting view: zendo holds each message whose request has no
/// answer, so it goes into the input, and a late answer finds none (HANDOFF-11, C-1 of #132).
pub(in crate::core::agent::conversation::transcript) fn resolve_sending(t: &mut Thread) {
    for s in &mut t.steers {
        if matches!(s.at, Held::Sending { .. }) {
            s.at = Held::Zendo;
        }
    }
    t.report = None;
}

/// A request that got no answer within `ANSWER_WITHIN` at `now`: zendo holds its messages again,
/// and a late answer finds none (FAIL-1, TICKET-1).
pub(in crate::core::agent::conversation::transcript) fn overdue(t: &mut Thread, now: Instant) {
    let (ended, dropped) = (t.busy.is_none(), t.report.clone().unwrap_or_default());
    for s in &mut t.steers {
        if let Held::Sending { since, agent, .. } = s.at
            && now.saturating_duration_since(since) >= ANSWER_WITHIN
        {
            s.at = match ended {
                true => after_end(
                    SteerOutcome::Failed,
                    agent,
                    dropped.contains(&wire_id(s.out.n)),
                ),
                false if agent => Held::Agent,
                false => Held::Zendo,
            };
        }
    }
    settle_after_end(t);
}

/// The time at which the oldest request of `t` that has no answer is overdue.
pub(in crate::core::agent::conversation::transcript) fn due_at(t: &Thread) -> Option<Instant> {
    t.steers
        .iter()
        .filter_map(|s| match s.at {
            Held::Sending { since, .. } => Some(since + ANSWER_WITHIN),
            _ => None,
        })
        .min()
}

/// The time at which a stop of the turn of `t` that did not end is over (HANDOFF-6, C-3 of #132).
pub(in crate::core::agent::conversation::transcript) fn stop_due_at(t: &Thread) -> Option<Instant> {
    t.busy.and(t.stopping).map(|since| since + ANSWER_WITHIN)
}

/// A request of the thread has no answer yet: the next question waits for it (A-2 of #132).
pub(in crate::core::agent::conversation::transcript) fn sending(t: &Thread) -> bool {
    t.steers
        .iter()
        .any(|s| matches!(s.at, Held::Sending { .. }))
}

/// The turn of `t` ended by itself, with the drop report `dropped` of the adapter: a message that
/// the agent got or holds is the agent's; a dropped one waits in zendo (CLAUDE-82).
pub(in crate::core::agent::conversation::transcript) fn ended(
    t: &mut Thread,
    dropped: Option<Vec<String>>,
) {
    let dropped = dropped.unwrap_or_default();
    t.steers.retain_mut(|s| match s.at {
        Held::Read => false,
        Held::Agent if dropped.contains(&wire_id(s.out.n)) => {
            s.at = Held::Zendo;
            true
        }
        Held::Agent => false,
        Held::Zendo | Held::Sending { .. } => true,
    });
}

/// The question that goes when the turn of `t` ended: a message of `chat.send` that zendo holds
/// first, then the queue of `chat.send_now` (INTER-13, CLAUDE-66). None while a request has no
/// answer yet.
pub(in crate::core::agent::conversation::transcript) fn next_question(
    t: &mut Thread,
) -> Option<Outgoing> {
    if sending(t) {
        return None;
    }
    match t.steers.iter().position(|s| s.at == Held::Zendo) {
        Some(i) => Some(t.steers.remove(i).out),
        None => (!t.queue.is_empty()).then(|| t.queue.remove(0)),
    }
}

/// A stop of the turn of `t`, or its late end, or the end of the agent: each message that the
/// agent did not read leaves the thread, in the order sent: the queue, the messages that zendo
/// holds, and of the messages that the agent held, the ones that the adapter reports as dropped,
/// or with no report, all of them (CLAUDE-34, CLAUDE-75, CLAUDE-81).
pub(in crate::core::agent::conversation::transcript) fn not_read(
    t: &mut Thread,
    dropped: Option<Vec<String>>,
) -> Vec<Outgoing> {
    let back = |s: &Steer| match s.at {
        Held::Read => false,
        Held::Agent => dropped
            .as_ref()
            .is_none_or(|d| d.contains(&wire_id(s.out.n))),
        Held::Zendo | Held::Sending { .. } => true,
    };
    let steers = mem::take(&mut t.steers).into_iter();
    let mut outs: Vec<Outgoing> = steers.filter(|s| back(s)).map(|s| s.out).collect();
    outs.append(&mut t.queue);
    outs.sort_by_key(|o| o.n);
    outs
}

/// The messages that zendo holds leave the thread, in the order sent; the agent keeps its own
/// (HANDOFF-11, S72-10).
pub(in crate::core::agent::conversation::transcript) fn zendo_held(
    t: &mut Thread,
) -> Vec<Outgoing> {
    let (zendo, rest): (Vec<Steer>, Vec<Steer>) = mem::take(&mut t.steers)
        .into_iter()
        .partition(|s| s.at == Held::Zendo);
    t.steers = rest;
    let mut outs: Vec<Outgoing> = zendo.into_iter().map(|s| s.out).collect();
    outs.append(&mut t.queue);
    outs.sort_by_key(|o| o.n);
    outs
}

/// The user brought the message `text` back into the input with `up`: it leaves the thread where
/// zendo holds it; the agent keeps a message that it holds, and the thread says so (INTER-14).
pub(in crate::core::agent::conversation::transcript) fn take_back(
    t: &mut Thread,
    text: &str,
    now: Instant,
) -> Option<usize> {
    if let Some(i) = t.queue.iter().rposition(|o| o.question == text) {
        let out = t.queue.remove(i);
        t.taken.push((out.clone(), true));
        return Some(out.n);
    }
    let i = t.steers.iter().rposition(|s| s.out.question == text)?;
    if t.steers[i].at == Held::Zendo {
        let out = t.steers.remove(i).out;
        t.taken.push((out.clone(), false));
        return Some(out.n);
    }
    let went = "this message already went to the agent: it stays with the agent";
    t.push(Item::Info(went.into()), now);
    None
}

/// The browse of the history left the message `text`, which `up` took back: it waits again at its
/// place, in the order sent (INTER-14, C-6 of #132).
pub(in crate::core::agent::conversation::transcript) fn give_back(t: &mut Thread, text: &str) {
    let Some(i) = t.taken.iter().rposition(|(o, _)| o.question == text) else {
        return;
    };
    let (out, queued) = t.taken.remove(i);
    if queued {
        let at = t.queue.partition_point(|o| o.n < out.n);
        return t.queue.insert(at, out);
    }
    t.steers.push(Steer {
        out,
        at: Held::Zendo,
    });
    t.steers.sort_by_key(|s| s.out.n);
}
